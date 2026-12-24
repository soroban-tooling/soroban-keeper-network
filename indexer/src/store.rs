//! Event storage and the state derived from it.
//!
//! The `events` table is append-only and authoritative. Every current-state
//! answer -- a task's status, a keeper's balance, the live fee -- is folded
//! from that history on read rather than maintained as separate mutable rows,
//! so derived state can never disagree with the events it came from.

use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::str::FromStr;

use crate::address::normalize_address;
use crate::events::{EventPayload, EventType, IndexedEvent};
use crate::state::{AdminConfig, KeeperSummary, TaskState};

/// Every query path that filters on a caller-supplied address goes through
/// this first (issue 0364), so a muxed (`M...`) address a caller pasted in
/// still matches the plain `G...` form ingestion always stores. A string
/// that fails to normalize (not a valid address at all) is passed through
/// unchanged rather than turned into an error -- the existing behavior for
/// a garbage filter/path segment is "matches nothing", which normalization
/// failing does not need to change.
fn normalized_or_as_given(address: &str) -> String {
    normalize_address(address).unwrap_or_else(|_| address.to_string())
}

/// Handle to the event store.
#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
}

/// A page of events plus the cursor to resume from.
#[derive(Debug, Clone)]
pub struct EventPage {
    pub events: Vec<IndexedEvent>,
    /// Cursor to pass as `after` to fetch the next page, absent at the end.
    pub next_cursor: Option<i64>,
}

/// Where ingestion has reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint {
    pub last_ledger: u32,
    pub backfill_complete: bool,
}

impl Store {
    /// Open the store at `database_url` and apply any pending migrations.
    pub async fn connect(database_url: &str) -> Result<Self> {
        let options = SqliteConnectOptions::from_str(database_url)
            .with_context(|| format!("invalid database url: {database_url}"))?
            .create_if_missing(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(options)
            .await
            .context("connecting to the event store")?;

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .context("applying migrations")?;

        Ok(Self { pool })
    }

    /// Store one event, ignoring it if it has already been ingested.
    ///
    /// Returns the stored event with its assigned cursor, or `None` when the
    /// event was already present. Re-reading a ledger -- an overlapping
    /// backfill page, a retried poll -- is therefore harmless.
    pub async fn insert_event(
        &self,
        ledger: u32,
        ledger_close_time: i64,
        tx_hash: &str,
        event_index: u32,
        payload: &EventPayload,
    ) -> Result<Option<IndexedEvent>> {
        let encoded = serde_json::to_string(payload).context("encoding event payload")?;
        let event_type = payload.event_type();

        let inserted = sqlx::query(
            "INSERT INTO events (
                 ledger, ledger_close_time, tx_hash, event_index,
                 event_type, task_id, owner_address, keeper_address,
                 condition_address, payload
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (tx_hash, event_index) DO NOTHING
             RETURNING cursor",
        )
        .bind(ledger)
        .bind(ledger_close_time)
        .bind(tx_hash)
        .bind(event_index)
        .bind(event_type.as_str())
        .bind(payload.task_id().map(|id| id as i64))
        .bind(payload.owner())
        .bind(payload.keeper())
        .bind(payload.condition())
        .bind(&encoded)
        .fetch_optional(&self.pool)
        .await
        .context("inserting event")?;

        Ok(inserted.map(|row| IndexedEvent {
            cursor: row.get::<i64, _>("cursor"),
            ledger,
            ledger_close_time,
            tx_hash: tx_hash.to_string(),
            event_index,
            event_type,
            payload: payload.clone(),
        }))
    }

    /// Read a page of events after `after`, oldest first.
    ///
    /// Paging on the monotonic cursor rather than an offset means a page
    /// boundary stays correct even when events are ingested mid-traversal.
    pub async fn events_after(
        &self,
        after: Option<i64>,
        limit: u32,
        event_type: Option<EventType>,
        address: Option<&str>,
    ) -> Result<EventPage> {
        // Fetch one extra row to learn whether a further page exists without a
        // second COUNT query.
        let fetch = i64::from(limit) + 1;
        let normalized_address = address.map(normalized_or_as_given);

        let rows = sqlx::query(
            "SELECT cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events
             WHERE cursor > ?1
               AND (?2 IS NULL OR event_type = ?2)
               AND (?3 IS NULL OR owner_address = ?3 OR keeper_address = ?3)
             ORDER BY cursor ASC
             LIMIT ?4",
        )
        .bind(after.unwrap_or(0))
        .bind(event_type.map(EventType::as_str))
        .bind(normalized_address)
        .bind(fetch)
        .fetch_all(&self.pool)
        .await
        .context("reading event page")?;

        let has_more = rows.len() as i64 > i64::from(limit);
        let mut events = Vec::with_capacity(rows.len().min(limit as usize));
        for row in rows.into_iter().take(limit as usize) {
            events.push(row_to_event(&row)?);
        }
        let next_cursor = if has_more {
            events.last().map(|e| e.cursor)
        } else {
            None
        };

        Ok(EventPage {
            events,
            next_cursor,
        })
    }

    /// Every event for one task, oldest first.
    pub async fn task_history(&self, task_id: u64) -> Result<Vec<IndexedEvent>> {
        let rows = sqlx::query(
            "SELECT cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events WHERE task_id = ? ORDER BY cursor ASC",
        )
        .bind(task_id as i64)
        .fetch_all(&self.pool)
        .await
        .context("reading task history")?;

        rows.iter().map(row_to_event).collect()
    }

    /// Bounded task history, oldest first, up to `limit` events.
    pub async fn task_history_bounded(
        &self,
        task_id: u64,
        limit: u32,
    ) -> Result<Vec<IndexedEvent>> {
        let rows = sqlx::query(
            "SELECT cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events WHERE task_id = ? ORDER BY cursor ASC LIMIT ?",
        )
        .bind(task_id as i64)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await
        .context("reading bounded task history")?;

        rows.iter().map(row_to_event).collect()
    }

    /// Current state of one task, folded from its full history.
    ///
    /// Returns `None` for a task the indexer has never seen a registration
    /// for. A task's live reward is only correct after folding in every
    /// `RewardIncreased`, which is why this reads the history rather than
    /// trusting the registration row alone.
    pub async fn task_state(&self, task_id: u64) -> Result<Option<TaskState>> {
        let history = self.task_history(task_id).await?;
        Ok(TaskState::fold(task_id, &history))
    }

    /// Batch load task states for a slice of task ids in a single query.
    pub async fn task_states(&self, task_ids: &[u64]) -> Result<Vec<TaskState>> {
        if task_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut qb = sqlx::QueryBuilder::new(
            "SELECT task_id, cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events
             WHERE task_id IN (",
        );
        let mut separated = qb.separated(", ");
        for id in task_ids {
            separated.push_bind(*id as i64);
        }
        separated.push_unseparated(") ORDER BY cursor ASC");

        let rows = qb
            .build()
            .fetch_all(&self.pool)
            .await
            .context("batch reading task events")?;

        let mut events_by_task: std::collections::HashMap<u64, Vec<IndexedEvent>> =
            std::collections::HashMap::new();
        for row in rows {
            let task_id: i64 = row.get("task_id");
            let event = row_to_event(&row)?;
            events_by_task
                .entry(task_id as u64)
                .or_default()
                .push(event);
        }

        let mut tasks = Vec::with_capacity(task_ids.len());
        for id in task_ids {
            if let Some(events) = events_by_task.get(id) {
                if let Some(task) = TaskState::fold(*id, events) {
                    tasks.push(task);
                }
            }
        }

        Ok(tasks)
    }

    /// Paged task ids registered by an owner, newest first.
    pub async fn task_ids_by_owner_paged(
        &self,
        owner: &str,
        after: Option<u64>,
        limit: u32,
    ) -> Result<(Vec<u64>, Option<u64>)> {
        let fetch = i64::from(limit) + 1;
        let rows = sqlx::query(
            "SELECT DISTINCT task_id FROM events
             WHERE owner_address = ?1 AND task_id IS NOT NULL
               AND (?2 IS NULL OR task_id < ?2)
             ORDER BY task_id DESC
             LIMIT ?3",
        )
        .bind(normalized_or_as_given(owner))
        .bind(after.map(|a| a as i64))
        .bind(fetch)
        .fetch_all(&self.pool)
        .await
        .context("reading task ids by owner")?;

        let has_more = rows.len() as i64 > i64::from(limit);
        let ids: Vec<u64> = rows
            .into_iter()
            .take(limit as usize)
            .map(|r| r.get::<i64, _>("task_id") as u64)
            .collect();
        let next_cursor = if has_more { ids.last().copied() } else { None };
        Ok((ids, next_cursor))
    }

    /// Task ids registered by an owner, newest first.
    pub async fn task_ids_by_owner(&self, owner: &str) -> Result<Vec<u64>> {
        let rows = sqlx::query(
            "SELECT DISTINCT task_id FROM events
             WHERE owner_address = ? AND task_id IS NOT NULL
             ORDER BY task_id DESC",
        )
        .bind(normalized_or_as_given(owner))
        .fetch_all(&self.pool)
        .await
        .context("reading tasks by owner")?;

        Ok(rows
            .iter()
            .map(|r| r.get::<i64, _>("task_id") as u64)
            .collect())
    }

    /// Paged task ids claimed or executed by a keeper, newest first.
    pub async fn task_ids_by_keeper_paged(
        &self,
        keeper: &str,
        after: Option<u64>,
        limit: u32,
    ) -> Result<(Vec<u64>, Option<u64>)> {
        let fetch = i64::from(limit) + 1;
        let rows = sqlx::query(
            "SELECT DISTINCT task_id FROM events
             WHERE keeper_address = ?1 AND task_id IS NOT NULL
               AND (?2 IS NULL OR task_id < ?2)
             ORDER BY task_id DESC
             LIMIT ?3",
        )
        .bind(normalized_or_as_given(keeper))
        .bind(after.map(|a| a as i64))
        .bind(fetch)
        .fetch_all(&self.pool)
        .await
        .context("reading task ids by keeper")?;

        let has_more = rows.len() as i64 > i64::from(limit);
        let ids: Vec<u64> = rows
            .into_iter()
            .take(limit as usize)
            .map(|r| r.get::<i64, _>("task_id") as u64)
            .collect();
        let next_cursor = if has_more { ids.last().copied() } else { None };
        Ok((ids, next_cursor))
    }

    /// Task ids a keeper has claimed or executed, newest first.
    pub async fn task_ids_by_keeper(&self, keeper: &str) -> Result<Vec<u64>> {
        let rows = sqlx::query(
            "SELECT DISTINCT task_id FROM events
             WHERE keeper_address = ? AND task_id IS NOT NULL
             ORDER BY task_id DESC",
        )
        .bind(normalized_or_as_given(keeper))
        .fetch_all(&self.pool)
        .await
        .context("reading tasks by keeper")?;

        Ok(rows
            .iter()
            .map(|r| r.get::<i64, _>("task_id") as u64)
            .collect())
    }

    /// Everything the indexer knows about one keeper.
    ///
    /// The credited balance is exposed as its own field rather than left for
    /// each consumer to recompute: executions credit `net_reward`, withdrawals
    /// debit `amount`, and the difference is what the contract's
    /// `keeper_balance` view reports once the indexer is caught up.
    pub async fn keeper_summary(&self, keeper: &str) -> Result<KeeperSummary> {
        let keeper = normalized_or_as_given(keeper);
        let rows = sqlx::query(
            "SELECT cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events WHERE keeper_address = ? ORDER BY cursor ASC",
        )
        .bind(&keeper)
        .fetch_all(&self.pool)
        .await
        .context("reading keeper events")?;

        let events: Vec<IndexedEvent> = rows.iter().map(row_to_event).collect::<Result<_>>()?;
        Ok(KeeperSummary::fold(&keeper, &events))
    }

    /// Current admin configuration, folded from the admin event history.
    pub async fn admin_config(&self) -> Result<AdminConfig> {
        let rows = sqlx::query(
            "SELECT cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events
             WHERE event_type IN (
                 'initialized', 'paused', 'fee_updated', 'admin_transferred',
                 'min_reward_updated', 'fees_swept', 'upgraded'
             )
             ORDER BY cursor ASC",
        )
        .fetch_all(&self.pool)
        .await
        .context("reading admin events")?;

        let events: Vec<IndexedEvent> = rows.iter().map(row_to_event).collect::<Result<_>>()?;
        Ok(AdminConfig::fold(&events))
    }

    /// Read the ingestion checkpoint, absent on a fresh database.
    pub async fn checkpoint(&self) -> Result<Option<Checkpoint>> {
        let row = sqlx::query(
            "SELECT last_ledger, backfill_complete FROM ingest_checkpoint WHERE id = 1",
        )
        .fetch_optional(&self.pool)
        .await
        .context("reading ingest checkpoint")?;

        Ok(row.map(|r| Checkpoint {
            last_ledger: r.get::<i64, _>("last_ledger") as u32,
            backfill_complete: r.get::<i64, _>("backfill_complete") != 0,
        }))
    }

    /// Record ingestion progress.
    pub async fn save_checkpoint(&self, checkpoint: Checkpoint) -> Result<()> {
        sqlx::query(
            "INSERT INTO ingest_checkpoint (id, last_ledger, backfill_complete, updated_at)
             VALUES (1, ?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET
                 last_ledger = ?1, backfill_complete = ?2, updated_at = ?3",
        )
        .bind(i64::from(checkpoint.last_ledger))
        .bind(i64::from(checkpoint.backfill_complete))
        .bind(chrono::Utc::now().timestamp())
        .execute(&self.pool)
        .await
        .context("saving ingest checkpoint")?;
        Ok(())
    }

    /// Open tasks (Pending or Claimed) grouped by oracle feed (oracle address + asset).
    ///
    /// Returns tasks that have an oracle price condition set, grouped by the
    /// (oracle_address, asset) pair. Within each feed, tasks are ordered by
    /// task_id descending.
    pub async fn open_tasks_by_feed(
        &self,
    ) -> Result<Vec<(String, String, i128, Vec<(u64, String, i128)>)>> {
        // Get all OraclePriceConditionSet events
        let rows = sqlx::query(
            "SELECT cursor, ledger, ledger_close_time, tx_hash, event_index, payload
             FROM events
             WHERE event_type = 'oracle_price_condition_set'
             ORDER BY cursor ASC",
        )
        .fetch_all(&self.pool)
        .await
        .context("reading oracle condition events")?;

        let events: Vec<IndexedEvent> = rows.iter().map(row_to_event).collect::<Result<_>>()?;

        // Build a map of task_id -> (oracle, asset, threshold)
        let mut task_feeds: std::collections::HashMap<u64, (String, String, i128)> =
            std::collections::HashMap::new();

        for event in &events {
            if let crate::events::EventPayload::OraclePriceConditionSet {
                task_id,
                oracle,
                asset,
                threshold,
            } = &event.payload
            {
                task_feeds.insert(*task_id, (oracle.clone(), asset.clone(), threshold.0));
            }
        }

        // Get all open tasks (pending or claimed) with their state
        let open_tasks = sqlx::query(
            "SELECT DISTINCT task_id FROM events
             WHERE (event_type = 'task_registered' OR event_type = 'task_claimed')
             AND task_id IS NOT NULL",
        )
        .fetch_all(&self.pool)
        .await
        .context("reading open tasks")?;

        let mut result: std::collections::HashMap<
            String,
            (String, String, i128, Vec<(u64, String, i128)>),
        > = std::collections::HashMap::new();

        for row in open_tasks {
            let task_id = row.get::<i64, _>("task_id") as u64;

            // Only include tasks that have an oracle condition set
            if let Some((oracle, asset, threshold)) = task_feeds.get(&task_id) {
                // Get the task state to verify it's actually open
                if let Some(state) = self.task_state(task_id).await? {
                    // Only include if status is Pending or Claimed
                    if state.status == crate::state::TaskStatus::Pending
                        || state.status == crate::state::TaskStatus::Claimed
                    {
                        let feed_key = format!("{}:{}", oracle, asset);
                        let entry = result.entry(feed_key.clone()).or_insert_with(|| {
                            (oracle.clone(), asset.clone(), *threshold, Vec::new())
                        });
                        entry.3.push((task_id, state.owner.clone(), state.reward.0));
                    }
                }
            }
        }

        // Convert to sorted result
        let mut result_vec: Vec<_> = result
            .into_iter()
            .map(|(_, (oracle, asset, threshold, mut tasks))| {
                tasks.sort_by(|a, b| b.0.cmp(&a.0)); // Sort tasks by id descending
                (oracle, asset, threshold, tasks)
            })
            .collect();

        // Sort by oracle address, then asset
        result_vec.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        Ok(result_vec)
    }

    /// Atomically record an alert incident if it has not already been seen.
    ///
    /// Returns `Ok(true)` when this call inserted a new row (the alert should
    /// be dispatched) and `Ok(false)` when the incident key already existed.
    pub async fn record_alert_incident(
        &self,
        incident_key: &str,
        rule_id: &str,
        dispatched_at: i64,
    ) -> Result<bool> {
        let res = sqlx::query(
            "INSERT INTO alert_incidents (incident_key, rule_id, dispatched_at)
             VALUES (?, ?, ?)
             ON CONFLICT (incident_key) DO NOTHING",
        )
        .bind(incident_key)
        .bind(rule_id)
        .bind(dispatched_at)
        .execute(&self.pool)
        .await
        .context("recording alert incident")?;

        Ok(res.rows_affected() > 0)
    }

    /// Delete a recorded alert incident so it may re-trigger if it recurs.
    pub async fn clear_alert_incident(&self, incident_key: &str) -> Result<()> {
        sqlx::query("DELETE FROM alert_incidents WHERE incident_key = ?")
            .bind(incident_key)
            .execute(&self.pool)
            .await
            .context("clearing alert incident")?;
        Ok(())
    }

    /// List all persisted alert incident keys.
    pub async fn list_alert_incidents(&self) -> Result<Vec<String>> {
        let rows = sqlx::query_scalar::<_, String>(
            "SELECT incident_key FROM alert_incidents ORDER BY incident_key",
        )
        .fetch_all(&self.pool)
        .await
        .context("listing alert incidents")?;
        Ok(rows)
    }

    /// The pool, for queries defined in other modules.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

/// Rebuild an [`IndexedEvent`] from a database row.
fn row_to_event(row: &sqlx::sqlite::SqliteRow) -> Result<IndexedEvent> {
    let encoded: String = row.get("payload");
    let payload: EventPayload =
        serde_json::from_str(&encoded).context("decoding stored event payload")?;

    Ok(IndexedEvent {
        cursor: row.get::<i64, _>("cursor"),
        ledger: row.get::<i64, _>("ledger") as u32,
        ledger_close_time: row.get::<i64, _>("ledger_close_time"),
        tx_hash: row.get("tx_hash"),
        event_index: row.get::<i64, _>("event_index") as u32,
        event_type: payload.event_type(),
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::I128;

    async fn store() -> Store {
        Store::connect("sqlite::memory:")
            .await
            .expect("in-memory store")
    }

    fn registered(task_id: u64, owner: &str, reward: i128) -> EventPayload {
        EventPayload::TaskRegistered {
            task_id,
            owner: owner.into(),
            reward: I128(reward),
            deadline: 5_000,
            condition: None,
        }
    }

    #[tokio::test]
    async fn migrations_apply_to_a_fresh_database() {
        let store = store().await;
        assert_eq!(store.checkpoint().await.expect("checkpoint read"), None);
    }

    #[tokio::test]
    async fn inserting_assigns_a_monotonic_cursor() {
        let store = store().await;
        let first = store
            .insert_event(10, 100, "tx1", 0, &registered(1, "GOWNER", 500))
            .await
            .expect("insert")
            .expect("new event");
        let second = store
            .insert_event(11, 110, "tx2", 0, &registered(2, "GOWNER", 700))
            .await
            .expect("insert")
            .expect("new event");

        assert!(second.cursor > first.cursor);
    }

    #[tokio::test]
    async fn re_ingesting_the_same_emission_is_a_no_op() {
        let store = store().await;
        let payload = registered(1, "GOWNER", 500);

        assert!(store
            .insert_event(10, 100, "tx1", 0, &payload)
            .await
            .expect("first insert")
            .is_some());
        // Same (tx_hash, event_index): an overlapping backfill page or a
        // retried poll must not duplicate the row.
        assert!(store
            .insert_event(10, 100, "tx1", 0, &payload)
            .await
            .expect("second insert")
            .is_none());

        let page = store
            .events_after(None, 10, None, None)
            .await
            .expect("page");
        assert_eq!(page.events.len(), 1);
    }

    #[tokio::test]
    async fn paging_walks_every_event_exactly_once() {
        let store = store().await;
        for i in 0..5u64 {
            store
                .insert_event(
                    10 + i as u32,
                    100,
                    &format!("tx{i}"),
                    0,
                    &registered(i, "GOWNER", 100),
                )
                .await
                .expect("insert");
        }

        let mut seen = Vec::new();
        let mut cursor = None;
        loop {
            let page = store
                .events_after(cursor, 2, None, None)
                .await
                .expect("page");
            seen.extend(page.events.iter().map(|e| e.cursor));
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }

        assert_eq!(seen.len(), 5);
        let mut sorted = seen.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 5, "no event returned twice");
    }

    #[tokio::test]
    async fn a_page_boundary_survives_ingestion_mid_traversal() {
        let store = store().await;
        for i in 0..4u64 {
            store
                .insert_event(
                    10 + i as u32,
                    100,
                    &format!("tx{i}"),
                    0,
                    &registered(i, "GOWNER", 100),
                )
                .await
                .expect("insert");
        }

        let first = store.events_after(None, 2, None, None).await.expect("page");
        let resume = first.next_cursor.expect("more pages");

        // A new event arrives between the client's two requests. With an
        // offset this would shift the window and skip a row; with a cursor the
        // second page still continues from where the first ended.
        store
            .insert_event(99, 990, "tx-late", 0, &registered(99, "GOWNER", 100))
            .await
            .expect("insert");

        let second = store
            .events_after(Some(resume), 2, None, None)
            .await
            .expect("page");

        let first_ids: Vec<i64> = first.events.iter().map(|e| e.cursor).collect();
        for event in &second.events {
            assert!(!first_ids.contains(&event.cursor), "no row served twice");
        }
        assert_eq!(second.events.len(), 2);
    }

    #[tokio::test]
    async fn filtering_by_type_and_address_narrows_the_feed() {
        let store = store().await;
        store
            .insert_event(10, 100, "tx1", 0, &registered(1, "GOWNER", 500))
            .await
            .expect("insert");
        store
            .insert_event(
                11,
                110,
                "tx2",
                0,
                &EventPayload::TaskClaimed {
                    task_id: 1,
                    keeper: "GKEEPER".into(),
                    claim_ledger: 11,
                },
            )
            .await
            .expect("insert");

        let claims = store
            .events_after(None, 10, Some(EventType::TaskClaimed), None)
            .await
            .expect("page");
        assert_eq!(claims.events.len(), 1);

        let by_keeper = store
            .events_after(None, 10, None, Some("GKEEPER"))
            .await
            .expect("page");
        assert_eq!(by_keeper.events.len(), 1);

        // The address filter matches either side, so an owner query finds the
        // registration without a separate endpoint.
        let by_owner = store
            .events_after(None, 10, None, Some("GOWNER"))
            .await
            .expect("page");
        assert_eq!(by_owner.events.len(), 1);
    }

    #[tokio::test]
    async fn a_muxed_address_query_finds_events_stored_under_the_plain_account() {
        // The end-to-end version of issue 0364's acceptance criterion:
        // ingestion always stores the plain G... form (`decode_address` in
        // rpc.rs can never itself see a muxed address -- see address.rs's
        // module doc), but a caller querying by the *muxed* form of that
        // same account must still find it, not silently see nothing.
        const ACCOUNT: &str = "GA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVSGZ";
        const MUXED_ID_ZERO: &str =
            "MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVAAAAAAAAAAAAAJLK";

        let store = store().await;
        store
            .insert_event(
                11,
                110,
                "tx1",
                0,
                &EventPayload::TaskClaimed {
                    task_id: 1,
                    keeper: ACCOUNT.into(),
                    claim_ledger: 11,
                },
            )
            .await
            .expect("insert");

        let by_plain_account = store
            .task_ids_by_keeper(ACCOUNT)
            .await
            .expect("query by plain account");
        let by_muxed_account = store
            .task_ids_by_keeper(MUXED_ID_ZERO)
            .await
            .expect("query by muxed account");

        assert_eq!(by_plain_account, vec![1]);
        assert_eq!(
            by_plain_account, by_muxed_account,
            "querying by the muxed form of the same account must find the same rows",
        );

        // Same guarantee through events_after's address filter.
        let feed_by_muxed = store
            .events_after(None, 10, None, Some(MUXED_ID_ZERO))
            .await
            .expect("page")
            .events;
        assert_eq!(feed_by_muxed.len(), 1);

        // And through keeper_summary, whose returned `keeper` field should
        // also be the canonical form, not whatever the caller happened to
        // pass in.
        let summary = store
            .keeper_summary(MUXED_ID_ZERO)
            .await
            .expect("keeper summary by muxed account");
        assert_eq!(summary.keeper, ACCOUNT);
    }

    #[tokio::test]
    async fn checkpoint_round_trips() {
        let store = store().await;
        let checkpoint = Checkpoint {
            last_ledger: 4_200,
            backfill_complete: false,
        };
        store.save_checkpoint(checkpoint).await.expect("save");
        assert_eq!(store.checkpoint().await.expect("read"), Some(checkpoint));

        let advanced = Checkpoint {
            last_ledger: 4_500,
            backfill_complete: true,
        };
        store.save_checkpoint(advanced).await.expect("save");
        assert_eq!(store.checkpoint().await.expect("read"), Some(advanced));
    }

    #[tokio::test]
    async fn schema_matches_docs_indexer_schema_md() {
        // Introspects a freshly migrated database rather than trusting the
        // migration files match what docs/INDEXER_SCHEMA.md describes -- if
        // a future migration adds, removes, or renames a table or column
        // without updating that doc, this fails instead of the two silently
        // drifting apart (issue 0372's acceptance criterion).
        let store = store().await;

        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_master
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name != '_sqlx_migrations'
             ORDER BY name",
        )
        .fetch_all(store.pool())
        .await
        .expect("listing tables");

        assert_eq!(
            tables,
            vec![
                "alert_incidents",
                "api_keys",
                "events",
                "ingest_checkpoint",
                "ledger_fingerprints"
            ],
            "docs/INDEXER_SCHEMA.md documents exactly these tables; update both together",
        );

        for (table, expected_columns) in [
            (
                "alert_incidents",
                &["incident_key", "rule_id", "dispatched_at"][..],
            ),
            (
                "events",
                &[
                    "cursor",
                    "ledger",
                    "ledger_close_time",
                    "tx_hash",
                    "event_index",
                    "event_type",
                    "task_id",
                    "owner_address",
                    "keeper_address",
                    "payload",
                    "condition_address",
                ][..],
            ),
            (
                "ingest_checkpoint",
                &["id", "last_ledger", "backfill_complete", "updated_at"][..],
            ),
            (
                "ledger_fingerprints",
                &[
                    "contract_id",
                    "ledger",
                    "event_count",
                    "digest",
                    "first_seen_at",
                ][..],
            ),
            (
                "api_keys",
                &[
                    "key_id",
                    "label",
                    "secret_hash",
                    "rate_limit_per_minute",
                    "created_at",
                    "revoked_at",
                ][..],
            ),
        ] {
            let columns: Vec<String> = sqlx::query_scalar(&format!(
                "SELECT name FROM pragma_table_info('{table}') ORDER BY cid"
            ))
            .fetch_all(store.pool())
            .await
            .unwrap_or_else(|error| panic!("listing columns for {table}: {error}"));

            assert_eq!(
                columns, expected_columns,
                "docs/INDEXER_SCHEMA.md's `{table}` column list is out of date",
            );
        }
    }
}
