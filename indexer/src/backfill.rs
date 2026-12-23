//! Catching up from contract genesis, and staying caught up.
//!
//! Backfill and steady-state polling are the same walk: read a ledger range,
//! hand every event to [`Ingestor::ingest_batch`], checkpoint, repeat. They
//! differ only in the range being walked and in whether there is a delay
//! between pages. There is deliberately no backfill-specific parser -- one
//! parsing path means the two cannot drift as the event set evolves.

use anyhow::{Context, Result};
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use crate::ingest::{IngestOutcome, Ingestor};
use crate::progress::IngestionProgress;
use crate::reorg::{LedgerDiscrepancyError, Observation, ReorgDetector};
use crate::rpc::{EventSource, RawEvent};
use crate::store::Checkpoint;

/// Drives ingestion over a ledger range.
pub struct Backfiller<S: EventSource> {
    source: S,
    ingestor: Ingestor,
    contract_id: String,
    page_size: u32,
    detector: ReorgDetector,
    progress: IngestionProgress,
}

/// What a completed backfill did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BackfillReport {
    /// Events stored for the first time.
    pub stored: usize,
    /// Events already present, skipped idempotently.
    pub duplicates: usize,
    /// Events whose topic pair this indexer does not recognise.
    pub unrecognised: usize,
    /// Pages requested from the event source.
    pub pages: usize,
    /// Highest ledger ingested.
    pub last_ledger: u32,
}

impl BackfillReport {
    fn absorb(&mut self, outcome: IngestOutcome) {
        self.stored += outcome.stored;
        self.duplicates += outcome.duplicates;
        self.unrecognised += outcome.unrecognised;
        self.pages += 1;
    }
}

impl<S: EventSource> Backfiller<S> {
    pub fn new(
        source: S,
        ingestor: Ingestor,
        contract_id: impl Into<String>,
        page_size: u32,
    ) -> Self {
        let detector = ReorgDetector::new(ingestor.store().pool().clone());
        Self {
            source,
            ingestor,
            contract_id: contract_id.into(),
            page_size: page_size.max(1),
            detector,
            progress: IngestionProgress::new(),
        }
    }

    /// Handle to the shared ingestion-progress state (issue #359).
    ///
    /// The walk updates it on every cycle; the API's health check reads the
    /// lag off it. Cloneable, so the server can hold one while the walk
    /// keeps writing.
    pub fn progress(&self) -> IngestionProgress {
        self.progress.clone()
    }

    /// Fingerprint every ledger this page covers, and stop if one of them now
    /// reads differently than it did before.
    ///
    /// Runs *before* the page is ingested, so a contradicted ledger's events
    /// are never applied on top of the ones already stored for it. That is what
    /// keeps the database from ever holding a mix of two views of one ledger:
    /// it is not that a mix is repaired afterwards, it is that one is never
    /// created.
    ///
    /// See [`crate::reorg`] for why the policy is detect-and-alert rather than
    /// auto-reconcile.
    async fn check_page(&self, events: &[RawEvent]) -> Result<()> {
        let mut ledgers: Vec<u32> = events.iter().map(|event| event.ledger).collect();
        ledgers.sort_unstable();
        ledgers.dedup();

        for ledger in ledgers {
            if let Observation::Discrepant(discrepancy) = self
                .detector
                .observe(&self.contract_id, ledger, events)
                .await?
            {
                return Err(LedgerDiscrepancyError(discrepancy).into());
            }
        }
        Ok(())
    }

    /// The ledger the next walk should start from.
    ///
    /// A stored checkpoint wins over the configured start ledger, which is
    /// what makes an interrupted backfill resume rather than restart. The
    /// resume point is the checkpointed ledger *plus one*: that ledger was
    /// fully ingested before the checkpoint was written.
    pub async fn resume_ledger(&self, configured_start: u32) -> Result<u32> {
        let checkpoint = self.ingestor.store().checkpoint().await?;
        Ok(match checkpoint {
            Some(cp) => cp.last_ledger.saturating_add(1),
            None => configured_start,
        })
    }

    /// Walk from `configured_start` (or the checkpoint) to the chain tip.
    ///
    /// Each page is checkpointed after its events are stored, so an
    /// interruption costs at most the page in flight -- and re-reading that
    /// page on restart is harmless, because ingestion is idempotent.
    pub async fn run_to_tip(&self, configured_start: u32) -> Result<BackfillReport> {
        let mut next = self.resume_ledger(configured_start).await?;
        let tip = self
            .source
            .latest_ledger()
            .await
            .context("reading the chain tip")?;
        self.progress.observe_tip(tip);
        // The resume point itself is progress: everything below it was fully
        // ingested by an earlier run, and lag must reflect that immediately
        // rather than only after this pass's first page.
        self.progress.observe_ingested(next.saturating_sub(1));

        let mut report = BackfillReport {
            last_ledger: next.saturating_sub(1),
            ..Default::default()
        };

        while next <= tip {
            let page = self
                .source
                .get_events(&self.contract_id, next, self.page_size)
                .await
                .with_context(|| format!("fetching events from ledger {next}"))?;

            self.check_page(&page.events).await?;

            let outcome = self.ingestor.ingest_batch(&page.events).await?;
            report.absorb(outcome);

            // Never trust a reported `latest_ledger_scanned` beyond the end of
            // the requested window when advancing the checkpoint: if the RPC
            // returns a truncated page while reporting a tip further ahead,
            // jumping to that tip would permanently skip unreturned events.
            let window_end = next.saturating_add(self.page_size - 1).min(tip);
            let is_potentially_truncated = page.events.len() >= self.page_size as usize;
            let scanned_through = if is_potentially_truncated {
                let max_event_ledger = page.events.iter().map(|e| e.ledger).max().unwrap_or(next);
                max_event_ledger.min(window_end).max(next)
            } else {
                window_end
            };

            report.last_ledger = scanned_through;
            self.ingestor
                .store()
                .save_checkpoint(Checkpoint {
                    last_ledger: scanned_through,
                    backfill_complete: scanned_through >= tip,
                })
                .await?;
            // Only after the checkpoint: "ingested" here means the same thing
            // it means to a restart - stored and checkpointed, not in flight.
            self.progress.observe_ingested(scanned_through);

            next = scanned_through.saturating_add(1);
        }

        // A tip already behind the resume point means there is nothing to do,
        // but the checkpoint still needs to record that backfill is done so a
        // restart does not treat the database as fresh.
        if report.pages == 0 {
            self.ingestor
                .store()
                .save_checkpoint(Checkpoint {
                    last_ledger: report.last_ledger,
                    backfill_complete: true,
                })
                .await?;
        }

        self.progress.observe_cycle();
        Ok(report)
    }

    /// Backfill to the tip, then poll for new ledgers until `shutdown`
    /// resolves.
    ///
    /// The steady-state loop is the same walk with a delay between passes; it
    /// re-enters `run_to_tip`, so no second code path exists to drift.
    ///
    /// A signal is only acted on *between* passes or pages, never mid-write:
    /// `shutdown` is raced against the in-flight pass, but when `shutdown`
    /// wins that race the pass is not dropped -- it keeps running, bounded by
    /// `max_drain`, so a page already fetched still gets ingested and
    /// checkpointed rather than left half-applied. If `max_drain` elapses
    /// first, this returns anyway rather than hanging on a stuck cycle; the
    /// next start resumes from the last checkpoint, which is safe because
    /// `ingest_batch` is idempotent (issue 0230).
    pub async fn run_until_shutdown(
        &self,
        configured_start: u32,
        poll_interval: Duration,
        max_drain: Duration,
        mut shutdown: Pin<Box<dyn Future<Output = ()> + Send>>,
    ) -> Result<()> {
        let mut backoff = poll_interval;
        let max_backoff = poll_interval.saturating_mul(8);

        loop {
            let pass = self.run_to_tip(configured_start);
            tokio::pin!(pass);

            let delay = tokio::select! {
                biased;
                result = &mut pass => {
                    match result {
                        Ok(report) => {
                            self.log_pass(&report);
                            backoff = poll_interval;
                            poll_interval
                        }
                        Err(err) => {
                            if err.downcast_ref::<LedgerDiscrepancyError>().is_some() {
                                return Err(err);
                            }
                            tracing::warn!(
                                error = %format!("{err:#}"),
                                retry_in_secs = backoff.as_secs_f64(),
                                "transient ingestion error; keeping service alive and retrying after backoff",
                            );
                            let wait = backoff;
                            backoff = backoff.saturating_mul(2).min(max_backoff);
                            wait
                        }
                    }
                }
                _ = &mut shutdown => {
                    tracing::info!("shutdown requested; draining the in-flight ingestion pass");
                    match tokio::time::timeout(max_drain, &mut pass).await {
                        Ok(Ok(report)) => self.log_pass(&report),
                        Ok(Err(err)) => {
                            if err.downcast_ref::<LedgerDiscrepancyError>().is_some() {
                                return Err(err);
                            }
                            tracing::warn!(
                                error = %format!("{err:#}"),
                                "in-flight ingestion pass failed transiently during shutdown drain",
                            );
                        }
                        Err(_) => tracing::warn!(
                            max_drain_secs = max_drain.as_secs(),
                            "in-flight ingestion pass did not finish within the drain window; \
                             exiting anyway -- the next start resumes from the last checkpoint",
                        ),
                    }
                    return Ok(());
                }
            };

            tokio::select! {
                biased;
                () = tokio::time::sleep(delay) => {}
                _ = &mut shutdown => {
                    tracing::info!("shutdown requested between ingestion passes");
                    return Ok(());
                }
            }
        }
    }

    fn log_pass(&self, report: &BackfillReport) {
        if report.stored > 0 {
            tracing::info!(
                stored = report.stored,
                duplicates = report.duplicates,
                last_ledger = report.last_ledger,
                "ingested events"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::I128;
    use crate::rpc::fixture::FixtureSource;
    use crate::rpc::{RawEvent, RawValue};
    use crate::state::TaskStatus;
    use crate::store::Store;

    fn event(ledger: u32, tx: &str, topics: [&str; 2], values: Vec<RawValue>) -> RawEvent {
        RawEvent {
            ledger,
            ledger_close_time: i64::from(ledger) * 5,
            tx_hash: tx.to_string(),
            event_index: 0,
            topics: topics.iter().map(|t| (*t).to_string()).collect(),
            values,
        }
    }

    /// A task registered, claimed and executed, plus a partial withdrawal and
    /// a fee change -- enough to check every derived view after a backfill.
    fn history() -> Vec<RawEvent> {
        vec![
            event(
                100,
                "tx-init",
                ["init", "admin"],
                vec![
                    RawValue::Address("GADMIN".into()),
                    RawValue::Address("GTOKEN".into()),
                    RawValue::U32(100),
                ],
            ),
            event(
                101,
                "tx-reg",
                ["reg", "task"],
                vec![
                    RawValue::U64(1),
                    RawValue::Address("GOWNER".into()),
                    RawValue::I128(1_000),
                    RawValue::U64(9_000),
                ],
            ),
            event(
                150,
                "tx-claim",
                ["claim", "task"],
                vec![
                    RawValue::U64(1),
                    RawValue::Address("GKEEPER".into()),
                    RawValue::U32(150),
                ],
            ),
            event(
                200,
                "tx-exec",
                ["exec", "task"],
                vec![
                    RawValue::U64(1),
                    RawValue::Address("GKEEPER".into()),
                    RawValue::I128(990),
                    RawValue::Bytes("proof".into()),
                ],
            ),
            event(
                250,
                "tx-wdraw",
                ["wdraw", "reward"],
                vec![RawValue::Address("GKEEPER".into()), RawValue::I128(400)],
            ),
            event(
                300,
                "tx-fee",
                ["fee", "admin"],
                vec![RawValue::U32(100), RawValue::U32(250)],
            ),
        ]
    }

    async fn backfiller(source: FixtureSource, page_size: u32) -> Backfiller<FixtureSource> {
        let store = Store::connect("sqlite::memory:").await.expect("store");
        Backfiller::new(source, Ingestor::new(store), "CCONTRACT", page_size)
    }

    #[tokio::test]
    async fn a_fresh_database_backfills_from_the_configured_start_ledger() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        let report = backfiller.run_to_tip(100).await.expect("backfill");

        assert_eq!(report.stored, 6);
        assert_eq!(report.duplicates, 0);
        assert!(report.last_ledger >= 320);
    }

    #[tokio::test]
    async fn events_before_the_start_ledger_are_not_ingested() {
        // Starting at 200 skips the registration and claim: the walk begins
        // where it is told to, not at the earliest event available.
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        backfiller.run_to_tip(200).await.expect("backfill");

        let state = backfiller
            .ingestor
            .store()
            .task_state(1)
            .await
            .expect("query");
        // No TaskRegistered was ingested, so no task state is fabricated.
        assert_eq!(state, None);
    }

    #[tokio::test]
    async fn derived_views_match_the_contract_after_a_full_backfill() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 50).await;
        backfiller.run_to_tip(100).await.expect("backfill");
        let store = backfiller.ingestor.store();

        // get_task: executed, with the escrowed reward and the net payout.
        let task = store.task_state(1).await.expect("query").expect("task");
        assert_eq!(task.status, TaskStatus::Executed);
        assert_eq!(task.reward, I128(1_000));
        assert_eq!(task.net_reward, Some(I128(990)));
        assert_eq!(task.keeper.as_deref(), Some("GKEEPER"));

        // keeper_balance: 990 earned less 400 withdrawn.
        let keeper = store.keeper_summary("GKEEPER").await.expect("query");
        assert_eq!(keeper.credited_balance, I128(590));

        // get_fee_bps: the latest FeeUpdated wins over Initialized.
        let config = store.admin_config().await.expect("query");
        assert_eq!(config.fee_bps, Some(250));
        assert_eq!(config.admin.as_deref(), Some("GADMIN"));
    }

    #[tokio::test]
    async fn an_interrupted_backfill_resumes_from_its_checkpoint() {
        let source = FixtureSource::new(history(), 320);
        let backfiller = backfiller(source.clone(), 50).await;

        // Fail part-way through, after some pages have been checkpointed.
        source.fail_once_at(210);
        let err = backfiller.run_to_tip(100).await.expect_err("interrupted");
        assert!(err.to_string().contains("fetching events from ledger"));

        let checkpoint = backfiller
            .ingestor
            .store()
            .checkpoint()
            .await
            .expect("query")
            .expect("progress was checkpointed before the failure");
        // Pages of 50 from ledger 100: the page covering 200-249 is the one
        // that failed, so everything through 199 is saved and 200 onward is
        // not -- the checkpoint records completed pages only.
        assert_eq!(checkpoint.last_ledger, 199, "earlier pages were saved");
        assert!(!checkpoint.backfill_complete);

        // Resuming picks up after the checkpoint rather than at ledger 100.
        let resume = backfiller.resume_ledger(100).await.expect("resume point");
        assert_eq!(resume, checkpoint.last_ledger + 1);

        let report = backfiller.run_to_tip(100).await.expect("resumed backfill");
        assert_eq!(report.duplicates, 0, "already-stored pages are not re-read");

        // The end state is the same as an uninterrupted run.
        let task = backfiller
            .ingestor
            .store()
            .task_state(1)
            .await
            .expect("query")
            .expect("task");
        assert_eq!(task.status, TaskStatus::Executed);
        let config = backfiller
            .ingestor
            .store()
            .admin_config()
            .await
            .expect("query");
        assert_eq!(config.fee_bps, Some(250));
    }

    #[tokio::test]
    async fn re_running_a_completed_backfill_stores_nothing_new() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        let first = backfiller.run_to_tip(100).await.expect("backfill");
        assert_eq!(first.stored, 6);

        // Restarting the service must not duplicate history. Nothing is
        // re-read at all, because the checkpoint has moved past the tip.
        let second = backfiller.run_to_tip(100).await.expect("second run");
        assert_eq!(second.stored, 0);
        assert_eq!(second.duplicates, 0);

        let page = backfiller
            .ingestor
            .store()
            .events_after(None, 100, None, None)
            .await
            .expect("feed");
        assert_eq!(page.events.len(), 6);
    }

    #[tokio::test]
    async fn a_ledger_range_with_no_events_still_advances() {
        // Events cluster at the start; the walk must still reach the tip
        // rather than stalling on an empty page.
        let sparse = vec![event(
            100,
            "tx-only",
            ["exp", "task"],
            vec![RawValue::U64(1)],
        )];
        let backfiller = backfiller(FixtureSource::new(sparse, 1_000), 100).await;

        let report = backfiller.run_to_tip(100).await.expect("backfill");
        assert_eq!(report.stored, 1);
        assert!(report.last_ledger >= 1_000, "reached the tip");
        assert!(report.pages >= 9, "walked the empty ranges too");
    }

    #[tokio::test]
    async fn backfill_completion_is_recorded_for_the_next_start() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        backfiller.run_to_tip(100).await.expect("backfill");

        let checkpoint = backfiller
            .ingestor
            .store()
            .checkpoint()
            .await
            .expect("query")
            .expect("checkpoint");
        assert!(checkpoint.backfill_complete);
    }

    /// A source that reports a ledger one way, then another way on the next
    /// poll -- the acceptance criterion's "mock RPC source that changes its
    /// answer between two polls", with no real reorg needed.
    fn contradicted_history() -> Vec<RawEvent> {
        let mut events = history();
        // Same ledger, same transaction, different payload: the owner address
        // the source reported for the registration has changed.
        for event in &mut events {
            if event.tx_hash == "tx-reg" {
                event.values[1] = RawValue::Address("GIMPOSTER".into());
            }
        }
        events
    }

    /// Rewind the checkpoint so the next walk re-reads a range it already
    /// ingested.
    ///
    /// This is how a ledger actually gets read twice in production: an operator
    /// rewinding to re-scan a range, or a crash between ingesting a page and
    /// checkpointing it. Both re-enter the same walk, which is where the
    /// detector sits.
    async fn rewind_to(backfiller: &Backfiller<FixtureSource>, ledger: u32) {
        backfiller
            .ingestor
            .store()
            .save_checkpoint(Checkpoint {
                last_ledger: ledger,
                backfill_complete: false,
            })
            .await
            .expect("rewind");
    }

    #[tokio::test]
    async fn a_source_that_contradicts_itself_halts_ingestion() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        backfiller.run_to_tip(100).await.expect("first pass");

        // Re-scan the same ledgers with the source now telling a different
        // story about the registration in ledger 101.
        let contradicting = FixtureSource::new(contradicted_history(), 320);
        let resumed = Backfiller::new(contradicting, backfiller.ingestor.clone(), "CCONTRACT", 100);
        rewind_to(&resumed, 99).await;

        let error = resumed
            .run_to_tip(100)
            .await
            .expect_err("a contradicted ledger must stop the walk");
        let message = format!("{error:#}");

        assert!(message.contains("reported inconsistently"), "{message}");
        assert!(
            message.contains("deterministic finality"),
            "the alert must say why this is an RPC-node problem rather than a reorg: {message}"
        );
        assert!(
            message.contains("no stored event was modified"),
            "the alert must say the database was left alone: {message}"
        );
    }

    #[tokio::test]
    async fn a_contradiction_leaves_the_stored_view_untouched() {
        // The acceptance asks that the database never hold a mix of old and new
        // data for one ledger. It never does, because the contradicted page is
        // refused before ingestion rather than repaired afterwards.
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        backfiller.run_to_tip(100).await.expect("first pass");

        let before = backfiller
            .ingestor
            .store()
            .task_history(1)
            .await
            .expect("before");
        let owner_before = backfiller
            .ingestor
            .store()
            .task_state(1)
            .await
            .expect("query")
            .expect("task")
            .owner;

        let contradicting = FixtureSource::new(contradicted_history(), 320);
        let resumed = Backfiller::new(contradicting, backfiller.ingestor.clone(), "CCONTRACT", 100);
        rewind_to(&resumed, 99).await;
        resumed.run_to_tip(100).await.expect_err("halts");

        let after = resumed
            .ingestor
            .store()
            .task_history(1)
            .await
            .expect("after");
        let owner_after = resumed
            .ingestor
            .store()
            .task_state(1)
            .await
            .expect("query")
            .expect("task")
            .owner;

        assert_eq!(before.len(), after.len(), "no event was added or removed");
        assert_eq!(
            owner_before, owner_after,
            "the contradicted value did not land"
        );
        assert_ne!(
            owner_after, "GIMPOSTER",
            "the second view must not have been applied"
        );
    }

    #[tokio::test]
    async fn a_rewound_rescan_of_an_unchanged_source_is_not_a_discrepancy() {
        // Re-reading a ledger is the ordinary case -- a rewind, a crash between
        // ingest and checkpoint, an overlapping page. It must not look like a
        // discrepancy, or the detector would fire on every normal restart.
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        backfiller.run_to_tip(100).await.expect("first pass");

        let same = FixtureSource::new(history(), 320);
        let resumed = Backfiller::new(same, backfiller.ingestor.clone(), "CCONTRACT", 100);
        rewind_to(&resumed, 99).await;

        let report = resumed.run_to_tip(100).await.expect("replay must succeed");
        assert_eq!(report.stored, 0, "nothing new stored");
        assert!(report.duplicates > 0, "the range really was re-read");
    }

    #[tokio::test]
    async fn steady_state_ingestion_uses_the_same_path_as_backfill() {
        let mut events = history();
        let source = FixtureSource::new(events.clone(), 320);
        let backfiller = backfiller(source, 100).await;
        backfiller.run_to_tip(100).await.expect("backfill");

        // A new event arrives after the initial catch-up. Re-entering the same
        // walk ingests it -- there is no separate steady-state parser.
        events.push(event(
            330,
            "tx-late",
            ["reg", "task"],
            vec![
                RawValue::U64(2),
                RawValue::Address("GOWNER".into()),
                RawValue::I128(77),
                RawValue::U64(9_999),
            ],
        ));
        let extended = FixtureSource::new(events, 340);
        let resumed = Backfiller::new(extended, backfiller.ingestor.clone(), "CCONTRACT", 100);

        let report = resumed.run_to_tip(100).await.expect("steady state pass");
        assert_eq!(report.stored, 1, "only the new event");

        let task = resumed
            .ingestor
            .store()
            .task_state(2)
            .await
            .expect("query")
            .expect("new task");
        assert_eq!(task.reward, I128(77));
    }

    fn immediate_shutdown() -> Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(async {})
    }

    fn never_shutdown() -> Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(std::future::pending())
    }

    #[tokio::test]
    async fn shutdown_before_any_pass_starts_stops_without_waiting_for_a_poll_interval() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;

        let result = tokio::time::timeout(
            Duration::from_secs(5),
            backfiller.run_until_shutdown(
                100,
                Duration::from_secs(3600),
                Duration::from_secs(5),
                immediate_shutdown(),
            ),
        )
        .await;

        assert!(
            result.is_ok(),
            "shutdown must be noticed without waiting out the (hour-long) poll interval"
        );
        result
            .expect("run_until_shutdown")
            .expect("no ingestion error");
    }

    #[tokio::test]
    async fn shutdown_mid_pass_drains_it_before_exiting() {
        let source = FixtureSource::new(history(), 320);
        // The very first `get_events` call sleeps, so shutdown (already
        // pending) is guaranteed to win the race against a pass that has
        // only just started -- simulating a signal arriving mid-cycle.
        source.delay_next(Duration::from_millis(30));
        let backfiller = backfiller(source, 100).await;

        backfiller
            .run_until_shutdown(
                100,
                Duration::from_secs(3600),
                Duration::from_secs(5),
                immediate_shutdown(),
            )
            .await
            .expect("run_until_shutdown");

        // The in-flight pass was drained, not truncated: its events are
        // stored and its checkpoint saved, exactly as an uninterrupted
        // backfill would leave them.
        let checkpoint = backfiller
            .ingestor
            .store()
            .checkpoint()
            .await
            .expect("checkpoint query")
            .expect("a checkpoint was saved");
        assert!(checkpoint.backfill_complete);
        assert_eq!(checkpoint.last_ledger, 320);

        let task = backfiller
            .ingestor
            .store()
            .task_state(1)
            .await
            .expect("query")
            .expect("task from the drained pass");
        assert_eq!(task.reward, I128(1_000));
        assert_eq!(task.status, TaskStatus::Executed);
    }

    #[tokio::test]
    async fn a_pass_stuck_past_max_drain_still_returns() {
        let source = FixtureSource::new(history(), 320);
        source.delay_next(Duration::from_secs(3600));
        let backfiller = backfiller(source, 100).await;

        let result = tokio::time::timeout(
            Duration::from_secs(5),
            backfiller.run_until_shutdown(
                100,
                Duration::from_secs(3600),
                Duration::from_millis(20),
                immediate_shutdown(),
            ),
        )
        .await;

        assert!(
            result.is_ok(),
            "max_drain must bound the wait even though the pass never finishes"
        );
        result
            .expect("run_until_shutdown")
            .expect("no ingestion error");
    }

    #[tokio::test]
    async fn shutdown_between_passes_stops_without_waiting_for_a_poll_interval() {
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;

        // First call: no shutdown yet, so the initial catch-up pass runs to
        // completion and the loop reaches the inter-pass sleep, which is
        // then immediately cut short by shutdown.
        let result = tokio::time::timeout(
            Duration::from_secs(5),
            backfiller.run_until_shutdown(
                100,
                Duration::from_secs(3600),
                Duration::from_secs(5),
                immediate_shutdown(),
            ),
        )
        .await;

        assert!(result.is_ok());
        result
            .expect("run_until_shutdown")
            .expect("no ingestion error");
    }

    #[tokio::test]
    async fn a_transient_rpc_failure_retries_and_catches_up_without_exiting() {
        let source = FixtureSource::new(history(), 320);
        source.fail_once_at(100);
        let backfiller = backfiller(source, 100).await;
        let progress = backfiller.progress();

        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        let handle = tokio::spawn(async move {
            backfiller
                .run_until_shutdown(
                    100,
                    Duration::from_millis(10),
                    Duration::from_secs(5),
                    Box::pin(async move {
                        let _ = rx.await;
                    }),
                )
                .await
        });

        tokio::time::timeout(Duration::from_secs(2), async {
            while progress.snapshot().lag_ledgers() != Some(0) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("backfiller must recover from transient failure and catch up");

        let _ = tx.send(());
        handle
            .await
            .expect("join")
            .expect("transient error must not abort run_until_shutdown");
    }
    #[tokio::test]
    async fn progress_reports_zero_lag_once_a_pass_reaches_the_tip() {
        // Issue #359: lag is updated on every ingestion cycle. After a full
        // pass the walk has both observed the tip and checkpointed through
        // it, so the metric reads caught-up - and the cycle counter proves
        // the loop actually ran rather than never starting.
        let backfiller = backfiller(FixtureSource::new(history(), 320), 100).await;
        let progress = backfiller.progress();
        assert_eq!(progress.snapshot().lag_ledgers(), None);

        backfiller.run_to_tip(100).await.expect("backfill");

        let snapshot = progress.snapshot();
        assert_eq!(snapshot.latest_known_ledger, Some(320));
        assert_eq!(snapshot.lag_ledgers(), Some(0));
        assert_eq!(snapshot.cycles, 1);
    }

    struct TruncatedPageSource {
        tip: u32,
        events: Vec<RawEvent>,
    }

    impl EventSource for TruncatedPageSource {
        async fn get_events(
            &self,
            _contract_id: &str,
            start_ledger: u32,
            limit: u32,
        ) -> Result<crate::rpc::EventPage> {
            let matching: Vec<RawEvent> = self
                .events
                .iter()
                .filter(|e| e.ledger >= start_ledger && e.ledger <= self.tip)
                .take(limit as usize)
                .cloned()
                .collect();
            Ok(crate::rpc::EventPage {
                events: matching,
                // Simulate RPC reporting tip N+100 even though page is truncated at ledger N.
                latest_ledger_scanned: self.tip,
            })
        }

        async fn latest_ledger(&self) -> Result<u32> {
            Ok(self.tip)
        }
    }

    #[tokio::test]
    async fn truncated_page_does_not_skip_checkpoint_to_reported_tip() {
        let ev1 = RawEvent {
            ledger: 100,
            ledger_close_time: 1_000,
            tx_hash: "tx1".into(),
            event_index: 0,
            topics: vec!["exp".into(), "task".into()],
            values: vec![crate::rpc::RawValue::U64(1)],
        };
        let ev2 = RawEvent {
            ledger: 150,
            ledger_close_time: 1_500,
            tx_hash: "tx2".into(),
            event_index: 0,
            topics: vec!["exp".into(), "task".into()],
            values: vec![crate::rpc::RawValue::U64(2)],
        };
        let source = TruncatedPageSource {
            tip: 200,
            events: vec![ev1, ev2],
        };
        // page_size = 1 forces truncation on the first page while RPC reports latest_ledger_scanned = 200.
        let store = Store::connect("sqlite::memory:").await.expect("store");
        let backfiller = Backfiller::new(source, Ingestor::new(store), "CCONTRACT", 1);
        let report = backfiller.run_to_tip(100).await.expect("run_to_tip");

        assert_eq!(report.stored, 2, "must not skip ev2 at ledger 150");
        assert_eq!(report.last_ledger, 200);
    }
}
