//! Tunable bounds and protocol constants.
//!
//! Every magic number the contract enforces lives here so a change is a
//! one-line edit rather than a hunt through the call sites.

// ─────────────────────────────────────────────────────────────────────────────
// Task parameter bounds
// ─────────────────────────────────────────────────────────────────────────────

/// Stellar closes a ledger roughly every 5 seconds. A lock window shorter than
/// this gives the claiming keeper no realistic chance to build and submit its
/// `execute_task` transaction before another keeper can reclaim the task out
/// from under it.
pub(crate) const MIN_LOCK_LEDGERS: u32 = 12; // ~1 minute

/// A lock window longer than this lets a single unresponsive keeper hold a
/// task hostage for the better part of a day, with no possibility of
/// takeover until `expire_task` becomes callable at the deadline.
pub(crate) const MAX_LOCK_LEDGERS: u32 = 17_280; // ~1 day

/// Persistent storage entries need enough runway to survive from
/// registration through claim and execution without lapsing mid-flight.
/// Below this, the TTL extension is not worth writing and risks the entry
/// (and its escrowed reward) becoming inaccessible before a keeper can act.
pub(crate) const MIN_TTL_LEDGERS: u32 = 1_000; // ~83 minutes

/// Bounded audit window retained for a task once it reaches a terminal state
/// (`Executed`, `Cancelled`, or `Expired`).
///
/// Terminal tasks are immutable history: nothing reads them back during the
/// lifecycle, and the registry has no unbounded list of old tasks. Renewing
/// `task.ttl_ledgers` on every terminal transition only burns ledger-write
/// budget keeping dead state alive for up to the caller's chosen TTL. The
/// terminal path instead tops an entry up to this short window (~83 minutes)
/// when it is nearly archived, long enough for an indexer to observe the
/// final event and for a short post-mortem read, without paying for the full
/// task TTL again.
pub(crate) const TERMINAL_TASK_TTL_LEDGERS: u32 = 1_000; // ~83 minutes

// ─────────────────────────────────────────────────────────────────────────────
// TTL constants
// ─────────────────────────────────────────────────────────────────────────────
//
// Soroban archives storage entries once their TTL reaches zero; an archived
// entry must be explicitly restored before it can be read or written again.
// Instance storage holds the admin, reward token, pause flag, fee, and task
// counter — every entry point reads it, so it must never be allowed to lapse
// on an actively-used contract.

/// Ledgers of instance-storage lifetime requested on each state-mutating
/// call. At ~5s per ledger this is roughly 6 days; renewing it on every
/// mutation means a contract that sees regular traffic never approaches
/// archival.
pub(crate) const INSTANCE_BUMP_LEDGERS: u32 = 100_000;
/// Renew instance TTL only once fewer than this many ledgers remain, so the
/// extension is a no-op on most calls and only costs resources when the
/// entry is genuinely approaching expiry.
pub(crate) const INSTANCE_BUMP_THRESHOLD: u32 = 50_000;

/// Ledgers of persistent-storage lifetime requested for a keeper's reward
/// balance entry each time it is credited. Mirrors [`INSTANCE_BUMP_LEDGERS`].
pub(crate) const KEEPER_BALANCE_BUMP_LEDGERS: u32 = 100_000;
/// Renew a keeper balance entry only once fewer than this many ledgers
/// remain. Mirrors [`INSTANCE_BUMP_THRESHOLD`].
pub(crate) const KEEPER_BALANCE_BUMP_THRESHOLD: u32 = 50_000;

/// Short audit TTL requested for terminal task entries (`Executed`,
/// `Cancelled`, `Expired`) so closing out a long-lived task does not pay full
/// `task.ttl_ledgers` archival rent on a dead record (~1 day at 5s/ledger).
pub(crate) const TERMINAL_TASK_TTL_LEDGERS: u32 = 17_280; // ~1 day

// ─────────────────────────────────────────────────────────────────────────────
// Contract
// ─────────────────────────────────────────────────────────────────────────────

/// Semantic version of the contract logic. Bumped on behavior changes so
/// off-chain clients and indexers can detect which ABI they are talking to.
///
/// - `1` — MVP lifecycle surface.
/// - `2` — `calldata` bounded by [`MAX_CALLDATA_LEN`], adding the
///   `CalldataTooLarge` error variant.
/// - `3` — batch registration: the `batch_register_tasks` and
///   `max_batch_size` entry points, the [`BatchTaskParams`] type, and the
///   `BatchTooLarge` / `EmptyBatch` / `BatchRewardCeilingExceeded` error
///   variants.
/// - `4` — optional on-chain proof verifier: `register_task`'s new
///   `verifier: Option<Address>` parameter, the `IKeeperVerifier` interface
///   `execute_task` calls before crediting the keeper, and the
///   `VerificationFailed` error / `TaskVerificationFailed` event. See
///   `docs/VERIFIER_DESIGN.md`.
/// - `5` — staking and slashing: `stake_deposit`, `initiate_unbond`/
///   `withdraw_stake`, admin `slash` with `raise_slash_appeal`/
///   `resolve_slash_appeal`, and the opt-in `set_min_stake` floor
///   `claim_task` now enforces when configured above zero. Adds the
///   `InsufficientStake` / `UnbondNotReady` / `UnbondAlreadyPending` /
///   `NoPendingUnbond` / `MinStakeNotMet` / `SlashNotFound` /
///   `AppealWindowClosed` / `AppealAlreadyRaised` / `NotSlashedKeeper`
///   error variants, the `KeeperStake`/`UnbondRequest`/`Slash` events, and
///   the `keeper_stake`/`pending_unbond`/`min_stake`/`get_slash` views.
///   Additive only — no existing entry point's signature changed, so a
///   v2-family contract upgrade is not required just to keep existing
///   functionality working. See `docs/STAKING_DESIGN.md`.
/// - `6` — task conditions: `register_task` and `Task` gain an optional
///   condition address, `claim_task` evaluates `ITaskCondition::is_met`
///   before changing claim state, and batch registration accepts the same
///   field. The registration event includes the condition and rejected
///   claims emit `ConditionNotMet`. See `docs/TASK_CONDITIONS_DESIGN.md`.
/// - `7` — bounded execution-dispute credits (issue #738):
///   [`MAX_PENDING_CREDITS`], the `max_pending_credits` view, and the
///   `TooManyPendingCredits` error. No existing entry point signature changed.
/// - `8` — E23 additive ABI surface: two-step admin transfer
///   (`propose_admin`/`accept_admin`), `matured_pending_rewards` /
///   `total_pending_rewards` views, and permissionless TTL renewal helpers
///   (`renew_task_ttl`/`renew_keeper_ttl`). Additive only.
pub const VERSION: u32 = 8;

/// Maximum `calldata` length, in bytes. Sized to hold an encoded contract
/// call — a target address, a function symbol, and a handful of scalar or
/// address arguments (an XDR-encoded `Address` is ~40 bytes, a `Symbol` up to
/// 32) — with headroom, without letting a task owner push storage and
/// re-serialisation cost onto the keepers and passers-by who load and
/// re-write this `Task` on every later lifecycle call (`claim_task`,
/// `execute_task`, and the permissionless `expire_task`).
pub const MAX_CALLDATA_LEN: u32 = 1024;

/// Maximum length, in bytes, of the `proof` accepted by `execute_task`.
/// Event data is charged against the paying keeper's transaction resource
/// budget, so an unbounded proof would make execution arbitrarily expensive.
/// 256 bytes comfortably fits a 32-byte tx hash or a small state witness —
/// the two shapes of proof this MVP expects — while keeping the emitted
/// event's cost bounded and predictable.
pub const MAX_PROOF_LEN: u32 = 256;

/// Maximum number of task ids a single [`KeeperRegistry::get_tasks`] or
/// [`KeeperRegistry::get_tasks_range`] call will accept.
///
/// Each id costs exactly one Persistent storage read, and every read is
/// charged against the transaction's read-entry and read-bytes resource
/// limits. A `Task` is dominated by its `calldata`, capped at
/// [`MAX_CALLDATA_LEN`] (1 KiB), so a worst-case batch of 50 reads moves on the
/// order of 50 KiB plus 50 ledger entries — comfortably inside a single
/// simulation on both counts, with room for the rest of a caller's footprint.
///
/// This is a deliberately conservative bound rather than the largest that
/// would fit: a batch read that intermittently exceeds the resource budget is
/// worse for a polling bot than one that is always cheap, because the failure
/// depends on the *contents* of the range rather than on anything the caller
/// controls. Callers needing more than 50 tasks issue several calls.
pub const MAX_BATCH_READ: u32 = 50;
/// Maximum number of entries accepted by
/// [`KeeperRegistry::batch_register_tasks`].
///
/// **This is a conservative bound, not yet an empirically measured one** —
/// measuring the real ceiling against Soroban's per-transaction CPU and
/// ledger-write budgets is backlog issue 0104's job, and this constant should
/// be revised (up or down) once that measurement lands. It exists now so an
/// oversized batch fails with [`KeeperError::BatchTooLarge`] rather than an
/// opaque host-level resource-exhaustion error the caller cannot act on.
///
/// Why 50: each entry writes one `Task`, whose `calldata` alone may be up to
/// [`MAX_CALLDATA_LEN`] (1024) bytes. At 50 entries that is ~50 KB of ledger
/// writes in a single transaction before the rest of the `Task` struct, the
/// per-entry token transfer, and the per-entry event are counted. Entry count
/// is therefore only half the story: a batch of small-`calldata` entries has
/// far more headroom than a batch of maximum-sized ones, and a caller who
/// packs both large payloads and many entries can still exhaust the budget
/// below this cap. See `docs/BATCH_OPERATIONS.md` §4.
pub const MAX_BATCH_SIZE: u32 = 50;

/// Maximum aggregate `calldata` bytes across all entries in a single
/// [`KeeperRegistry::batch_register_tasks`] call (issue #1012).
///
/// While each task is individually capped at [`MAX_CALLDATA_LEN`] (1 KiB) and
/// entry count at [`MAX_BATCH_SIZE`] (50), allowing 50 full 1 KiB payloads in
/// one transaction would write ~50 KiB of calldata alone before task metadata,
/// token transfers, and events. Capping aggregate calldata at 16 KiB keeps
/// worst-case batch transactions safely inside Soroban per-tx write-byte and
/// CPU limits.
pub const MAX_BATCH_CALLDATA_BYTES: u32 = 16_384;

/// Ledgers close roughly every 5 seconds on Stellar. Used only to sanity-check
/// that a task's storage outlives its deadline; a conservative estimate is
/// correct here because over-estimating the ledger rate over-provisions TTL.
pub(crate) const SECONDS_PER_LEDGER: u64 = 5;

/// Extra ledgers kept beyond the deadline so `expire_task` (and `cancel_task`/
/// `execute_task`) are still callable for a while after the deadline passes,
/// giving a margin against clock drift between the two units below.
pub(crate) const TTL_SAFETY_MARGIN_LEDGERS: u32 = 17_280; // ~1 day

/// Protocol fee applied when `FeeBps` has never been written. Kept at zero so
/// an uninitialized or partially-migrated registry can never silently skim
/// from a keeper's reward: a fee is a transfer of value away from the keeper,
/// and defaulting to charging one on a contract whose configuration is
/// unknown is the more surprising of the two failure modes.
pub const DEFAULT_FEE_BPS: u32 = 0;

// ─────────────────────────────────────────────────────────────────────────────
// E06 — Keeper Staking & Slashing (see `docs/STAKING_DESIGN.md`)
// ─────────────────────────────────────────────────────────────────────────────

/// Ledgers of persistent-storage lifetime requested for a keeper's stake
/// entry each time it is written. Mirrors [`KEEPER_BALANCE_BUMP_LEDGERS`].
pub(crate) const KEEPER_STAKE_BUMP_LEDGERS: u32 = 100_000;
/// Renew a keeper stake entry only once fewer than this many ledgers
/// remain. Mirrors [`KEEPER_BALANCE_BUMP_THRESHOLD`].
pub(crate) const KEEPER_STAKE_BUMP_THRESHOLD: u32 = 50_000;

/// Ledgers a keeper must wait after `initiate_unbond` before `withdraw_stake`
/// will release the requested amount (~5 days at 5s/ledger). Deliberately
/// longer than [`DISPUTE_WINDOW_LEDGERS`] so a dispute raised against recent
/// behavior always has time to be filed and a slash applied before the stake
/// backing that behavior becomes withdrawable, and deliberately kept below
/// [`INSTANCE_BUMP_LEDGERS`] (~6 days): an unbonding delay longer than the
/// instance-TTL renewal window would mean a single keeper's unbond request,
/// with no other contract traffic in between, could outlive the instance's
/// own storage TTL — this bound keeps that scenario impossible regardless of
/// how much (or little) other activity the registry sees while a request is
/// pending. See docs/STAKING_DESIGN.md §3.
pub const UNBOND_DELAY_LEDGERS: u32 = 86_400; // ~5 days

/// Ledgers a slashed keeper has to call `raise_slash_appeal` after a `slash`
/// before the slash becomes final (~3 days at 5s/ledger). See
/// docs/STAKING_DESIGN.md §4.1.
pub const DISPUTE_WINDOW_LEDGERS: u32 = 51_840; // ~3 days

/// Ceiling `set_dispute_window` enforces on the admin-configured
/// execution-dispute hold (issue 0293 / #421, docs/STAKING_DESIGN.md §4.2).
/// Deliberately below [`INSTANCE_BUMP_LEDGERS`]/[`KEEPER_BALANCE_BUMP_LEDGERS`]
/// for the same reason [`UNBOND_DELAY_LEDGERS`] is bounded below them: a
/// per-credit hold longer than the storage-TTL renewal window could let a
/// single pending credit, with no other contract traffic touching that
/// keeper's `PendingReward` entry in the meantime, outlive its own storage
/// TTL before it is ever finalized.
pub const MAX_EXECUTION_DISPUTE_WINDOW_LEDGERS: u32 = 86_400; // ~5 days

/// Maximum number of undisputed execution credits a keeper may have pending
/// at once (issue #738). Every credit is one `PendingCredit` entry in a single
/// Persistent storage vector, read and rewritten whole by `finalize_rewards`,
/// `dispute_execution`, `resolve_execution_dispute`, and the `pending_reward`
/// view. Bounding the vector bounds both the storage it can occupy and the
/// resource cost of every one of those paths. 50 matches the existing
/// `MAX_BATCH_READ` and `MAX_RECIPIENTS` limits and leaves ample room for a
/// busy keeper inside one transaction.
pub const MAX_PENDING_CREDITS: u32 = 50;

/// Highest floor `set_reputation_floor` accepts, in basis points: the score of
/// a keeper with only successes. Any higher floor would lock out every keeper.
pub const MAX_REPUTATION_FLOOR_BPS: u32 = 10_000;
