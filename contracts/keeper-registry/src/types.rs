//! Storage keys and the domain types they hold.

use soroban_sdk::{contracttype, Address, Bytes, Symbol};

// ─────────────────────────────────────────────────────────────────────────────
// Storage Keys
// ─────────────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    FeeBps,
    Paused,
    TaskCounter,
    RewardToken,
    Task(u64),
    KeeperReward(Address),
    /// Running total of protocol fees withheld from executed tasks, awaiting
    /// `sweep_fees`. Kept separate from task escrow so a sweep can never touch
    /// funds owed to owners or keepers.
    FeesAccrued,
    /// Minimum reward a task may be registered with. Guards against dust-spam
    /// tasks that would cost keepers more in fees than they pay out. Default 0.
    MinReward,

    // ─── E06 — Staking & Slashing (docs/STAKING_DESIGN.md) ─────────────
    /// A keeper's currently-bonded stake. Excludes anything mid-unbond —
    /// see [`UnbondRequest`]. Stored under its own key, never conflated
    /// with `KeeperReward`, mirroring the same separation-of-concerns
    /// reasoning that already keeps `FeesAccrued` distinct from task
    /// escrow (docs/STAKING_DESIGN.md §2).
    KeeperStake(Address),
    /// At most one pending unbond request per keeper.
    UnbondRequest(Address),
    /// Configurable minimum stake `claim_task` enforces, if any. Default 0
    /// (no requirement), mirroring `MinReward`. See
    /// docs/STAKING_DESIGN.md §6.
    MinStake,
    /// Monotonic id source for `Slash(u64)` records, mirroring
    /// `TaskCounter`.
    SlashCounter,
    /// One record per `slash` call, looked up by `raise_slash_appeal` /
    /// `resolve_slash_appeal`. See docs/STAKING_DESIGN.md §4.1.
    Slash(u64),
    /// Admin-configured ledgers a freshly `execute_task`-credited reward is
    /// held before `withdraw_rewards` will pay it out. Default 0 (disabled
    /// — a credit is withdrawable immediately, the unchanged wave-1 MVP
    /// behavior), mirroring `MinStake`/`MinReward`'s opt-in-via-admin-config
    /// posture. See docs/STAKING_DESIGN.md §4.2.
    DisputeWindowLedgers,
    /// A keeper's rewards still within their dispute window — a `Vec` of
    /// `PendingCredit`, ordered by `unlock_ledger`. Empty (or absent) once
    /// every credit for this keeper has either finalized into `KeeperReward`
    /// or been disputed away. Separate from `KeeperReward` so a dispute
    /// resolution can find and remove exactly the credit it is about, never
    /// touching an already-finalized balance.
    PendingReward(Address),
    /// Running slash count and total-slashed figure for a keeper (#425).
    /// Kept separate from the per-incident `Slash(u64)` record, which is
    /// looked up by id for appeals, not an aggregate a dashboard can read
    /// directly.
    SlashHistory(Address),

    // ─── E07 — Keeper Reputation ────────────────────────────────────────
    /// Minimum stored reputation score, in basis points, a keeper needs to
    /// claim a task. Default 0, which disables the check.
    ReputationFloor,
    /// Address proposed as the next admin by a two-step transfer, awaiting
    /// acceptance via `accept_admin`. Appended last so existing variant
    /// discriminants keep their XDR encodings.
    PendingAdmin,
}

// ─────────────────────────────────────────────────────────────────────────────
// Domain Types
// ─────────────────────────────────────────────────────────────────────────────

// ─── E01 — Contract Core Hardening ─────────────────────────────────────

/// The kind of automation this task represents.
/// Contributors: add new variants here as the network supports more use-cases.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TaskType {
    Liquidation = 0,
    OraclePricePush = 1,
    FundingRateUpdate = 2,
    LiquidityRebalance = 3,
    TtlExtension = 4,
    Custom = 5,
}

/// Lifecycle state of a task. Transitions are enforced by each function.
///
/// ```text
/// PENDING ──claim──▶ CLAIMED ──execute+verify(pass)──▶ EXECUTED
///    │                  │ ▲
///  cancel             expire│ execute+verify(reject, retryable)
///    ▼             (deadline│ (returns to CLAIMED for retry)
/// CANCELLED          passed)│
///                       ▼   │
///                    EXPIRED│
///                           └──────────────┘
/// ```
///
/// Note: When a verifier rejects an execution attempt, `execute_task` may
/// return the task to CLAIMED state (retryable failure), distinct from
/// terminal states like CANCELLED or EXPIRED.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TaskStatus {
    Pending = 0,
    Claimed = 1,
    Executed = 2,
    Cancelled = 3,
    Expired = 4,
}

/// Full task record stored in Persistent storage.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Task {
    /// Address that registered and funded this task.
    pub owner: Address,
    pub task_type: TaskType,
    /// Arbitrary bytes the keeper uses to reconstruct the target call
    /// off-chain. Bounded to [`MAX_CALLDATA_LEN`] at registration.
    pub calldata: Bytes,
    /// Reward escrowed in this contract (token units / XLM stroops).
    pub reward: i128,
    /// Unix timestamp (seconds) after which the task may be expired.
    pub deadline: u64,
    /// Ledger TTL for this storage entry.
    pub ttl_ledgers: u32,
    pub status: TaskStatus,

    /// Set when a keeper claims the task.
    pub claimer: Option<Address>,
    /// Ledger sequence at claim time — used to enforce the lock window.
    pub claim_ledger: Option<u32>,
    /// Ledgers the claimer holds exclusive rights before re-claim is allowed.
    pub lock_ledgers: u32,
    /// Optional on-chain proof verifier attached at registration
    /// (`docs/VERIFIER_DESIGN.md`). `None` means `execute_task` trusts the
    /// claimer's proof as before (the wave-1 MVP path, unchanged). `Some(addr)`
    /// means `execute_task` calls `addr`'s `IKeeperVerifier::verify` before
    /// crediting the keeper, rejecting with `KeeperError::VerificationFailed`
    /// if it returns `false` or panics. Any address is permitted — verifiers
    /// are permissionless, like keepers (design doc §5).
    pub verifier: Option<Address>,
    /// Optional on-chain condition predicate attached at registration
    /// (`docs/TASK_CONDITIONS_DESIGN.md`). `None` means the task has no
    /// condition check — execution proceeds based on status and lock window
    /// alone (the unchanged path). `Some(addr)` means both `claim_task` and
    /// `execute_task` check the condition before proceeding, rejecting with
    /// `KeeperError::ConditionFailed` if it returns `false` or panics.
    /// Any address is permitted — conditions are permissionless, like keepers
    /// (design doc §5).
    ///
    /// **Schema-evolution note (issue 0391):** This field was added after the
    /// initial Task struct was finalized. Soroban's XDR encoding for
    /// `#[contracttype]` struct fields added at the end is forward-compatible
    /// for reads of old data via `Option` defaulting — an old Task persisted
    /// before this field existed can still be deserialized after this change
    /// deploys, with `condition` reading as `None`. This has been verified
    /// against soroban-sdk v21.5.0 and later (per Soroban's XDR contract spec,
    /// new optional fields at the end of a struct default to their zero value
    /// when deserializing old data that predates the field). Tasks registered
    /// before this change will have `condition: None` and behave identically to
    /// today, with zero added cost or behavior change — exact same pattern that
    /// the `verifier` field (issue 0072) established. If future Soroban SDK
    /// versions change this behavior, a follow-up migration issue will be filed
    /// with the new findings.
    /// Optional on-chain predicate evaluated before a claim is written.
    /// `None` preserves the original claim path. A configured condition must
    /// implement `ITaskCondition`; false or failed calls reject the claim.
    pub condition: Option<Address>,
}

// ─── E05 — Batch Operations & Gas ──────────────────────────────────────

/// One entry in a [`KeeperRegistry::batch_register_tasks`] call — the same
/// fields `register_task` takes, minus `owner`, which is shared across the
/// whole batch (one auth for the batch, see `docs/BATCH_OPERATIONS.md` §2).
#[contracttype]
#[derive(Clone, Debug)]
pub struct BatchTaskParams {
    pub task_type: TaskType,
    pub calldata: Bytes,
    pub reward: i128,
    pub deadline: u64,
    pub ttl_ledgers: u32,
    pub lock_ledgers: u32,
    pub verifier: Option<Address>,
    /// Optional condition, with the same validation and semantics as
    /// `register_task`'s `condition` argument.
    pub condition: Option<Address>,
}

// ─── E06 — Staking & Slashing ───────────────────────────────────────────

/// A keeper's pending stake withdrawal, started by `initiate_unbond` and
/// only releasable via `withdraw_stake` once `unlock_ledger` has passed.
/// See docs/STAKING_DESIGN.md §3.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnbondRequest {
    pub amount: i128,
    /// First ledger sequence at which `withdraw_stake` will accept this
    /// request — inclusive, mirroring `lock_expired`'s `>=` boundary.
    pub unlock_ledger: u32,
}

/// A keeper's aggregate slash history, updated by every successful `slash`
/// call against that keeper (#425). Read by `slash_history` so a dashboard
/// or keeper bot can see a keeper's track record without replaying every
/// `Slashed` event.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SlashHistory {
    pub count: u32,
    pub total_slashed: i128,
}

/// One record of a `slash` call, kept so `raise_slash_appeal` /
/// `resolve_slash_appeal` can reference it by `slash_id` and so an appeal
/// can be applied at most once per incident. See docs/STAKING_DESIGN.md §4-5.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SlashRecord {
    pub keeper: Address,
    pub amount: i128,
    /// Portion of `amount` seized from a pending `UnbondRequest` (0 when
    /// `KeeperStake` alone covered the slash).
    pub from_unbond: i128,
    /// Original `unlock_ledger` of the pending `UnbondRequest` when
    /// `from_unbond > 0`, so an overturned appeal restores unbonding funds
    /// without resetting `UNBOND_DELAY_LEDGERS`.
    pub unbond_unlock_ledger: Option<u32>,
    pub reason: Symbol,
    /// Ledger sequence the slash occurred at — the appeal window is
    /// `DISPUTE_WINDOW_LEDGERS` from this value.
    pub ledger: u32,
    /// True once an appeal has been raised for this slash — a second
    /// `raise_slash_appeal` for the same `slash_id` is rejected rather
    /// than silently accepted, so a slash can be appealed at most once.
    pub appealed: bool,
}

/// One `execute_task` credit still within its dispute window (issue 0293 /
/// #421, docs/STAKING_DESIGN.md §4.2). Held in `DataKey::PendingReward`
/// until `unlock_ledger`, at which point (if undisputed) `finalize_rewards`
/// moves `net_reward` into the keeper's ordinary `KeeperReward` balance, or
/// (if disputed and the dispute is upheld) the credit is removed without
/// ever finalizing, and the keeper's *stake* is slashed instead
/// (docs/STAKING_DESIGN.md §5) — the reward itself simply never becomes
/// withdrawable, rather than being clawed back after the fact.
#[contracttype]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PendingCredit {
    pub task_id: u64,
    pub net_reward: i128,
    /// First ledger sequence at which this credit is eligible to finalize —
    /// inclusive, mirroring `lock_expired`'s `>=` boundary.
    pub unlock_ledger: u32,
    /// True once `dispute_execution` has been called against this credit's
    /// `task_id` — a disputed credit is excluded from finalization (it
    /// neither pays out nor silently disappears; `resolve_execution_dispute`
    /// decides its fate) rather than being finalized or removed by the
    /// unlock-ledger check alone.
    pub disputed: bool,
}
