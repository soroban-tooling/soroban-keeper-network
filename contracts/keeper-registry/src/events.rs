//! Event emission.
//!
//! Every event uses a two-symbol topic pair `(verb, noun)` so off-chain
//! consumers can filter without decoding the payload. The README event table
//! is the published contract for these shapes.

use soroban_sdk::{symbol_short, Address, Bytes, BytesN, Env, Symbol};

// ─────────────────────────────────────────────────────────────────────────────
// Events — emitted for off-chain keeper bots to consume
// ─────────────────────────────────────────────────────────────────────────────

// ─── E01 — Contract Core Hardening: task lifecycle ─────────────────────
// New task-lifecycle events go here.

pub fn emit_task_registered(
    e: &Env,
    task_id: u64,
    owner: &Address,
    reward: i128,
    deadline: u64,
    condition: Option<Address>,
) {
    e.events().publish(
        (symbol_short!("reg"), symbol_short!("task")),
        (task_id, owner.clone(), reward, deadline, condition),
    );
}

/// Emitted when an attached condition returns false or cannot be evaluated.
/// No claim state has been written when this event is produced.
pub fn emit_condition_not_met(e: &Env, task_id: u64, condition: &Address) {
    e.events().publish(
        (symbol_short!("condfail"), symbol_short!("task")),
        (task_id, condition.clone()),
    );
}

pub fn emit_task_claimed(e: &Env, task_id: u64, keeper: &Address) {
    e.events().publish(
        (symbol_short!("claim"), symbol_short!("task")),
        (task_id, keeper.clone(), e.ledger().sequence()),
    );
}

pub fn emit_task_executed(
    e: &Env,
    task_id: u64,
    keeper: &Address,
    net_reward: i128,
    proof: &Bytes,
) {
    e.events().publish(
        (symbol_short!("exec"), symbol_short!("task")),
        (task_id, keeper.clone(), net_reward, proof.clone()),
    );
}

pub fn emit_task_expired(e: &Env, task_id: u64) {
    e.events()
        .publish((symbol_short!("exp"), symbol_short!("task")), (task_id,));
}

pub fn emit_task_cancelled(e: &Env, task_id: u64, owner: &Address) {
    e.events().publish(
        (symbol_short!("cancel"), symbol_short!("task")),
        (task_id, owner.clone()),
    );
}

pub fn emit_rewards_withdrawn(e: &Env, keeper: &Address, amount: i128) {
    e.events().publish(
        (symbol_short!("wdraw"), symbol_short!("reward")),
        (keeper.clone(), amount),
    );
}

pub fn emit_reward_increased(e: &Env, task_id: u64, new_reward: i128) {
    e.events().publish(
        (symbol_short!("topup"), symbol_short!("task")),
        (task_id, new_reward),
    );
}

pub fn emit_deadline_extended(e: &Env, task_id: u64, new_deadline: u64) {
    e.events().publish(
        (symbol_short!("extend"), symbol_short!("task")),
        (task_id, new_deadline),
    );
}

// ─── E01 — Contract Core Hardening: admin ──────────────────────────────
// New admin/governance events go here.

pub fn emit_paused(e: &Env, paused: bool) {
    e.events()
        .publish((symbol_short!("paused"), symbol_short!("admin")), (paused,));
}

pub fn emit_fee_updated(e: &Env, old_bps: u32, new_bps: u32) {
    e.events().publish(
        (symbol_short!("fee"), symbol_short!("admin")),
        (old_bps, new_bps),
    );
}

pub fn emit_admin_transferred(e: &Env, old_admin: &Address, new_admin: &Address) {
    e.events().publish(
        (symbol_short!("admin"), symbol_short!("xfer")),
        (old_admin.clone(), new_admin.clone()),
    );
}

/// Emits an `(admin, prop)` event when the current admin proposes a successor.
pub fn emit_admin_transfer_proposed(e: &Env, current_admin: &Address, pending_admin: &Address) {
    e.events().publish(
        (symbol_short!("admin"), symbol_short!("prop")),
        (current_admin.clone(), pending_admin.clone()),
    );
}

/// Emits an `(admin, canc)` event when a pending admin transfer is cancelled.
pub fn emit_admin_transfer_cancelled(e: &Env, current_admin: &Address, pending_admin: &Address) {
    e.events().publish(
        (symbol_short!("admin"), symbol_short!("canc")),
        (current_admin.clone(), pending_admin.clone()),
    );
}

pub fn emit_min_reward_updated(e: &Env, old_min: i128, new_min: i128) {
    e.events().publish(
        (symbol_short!("minrwd"), symbol_short!("admin")),
        (old_min, new_min),
    );
}

pub fn emit_fees_swept(e: &Env, treasury: &Address, amount: i128, remaining: i128) {
    e.events().publish(
        (symbol_short!("sweep"), symbol_short!("admin")),
        (treasury.clone(), amount, remaining),
    );
}

pub fn emit_initialized(e: &Env, admin: &Address, reward_token: &Address, fee_bps: u32) {
    e.events().publish(
        (symbol_short!("init"), symbol_short!("admin")),
        (admin.clone(), reward_token.clone(), fee_bps),
    );
}

pub fn emit_upgraded(e: &Env, admin: &Address, new_wasm_hash: &BytesN<32>) {
    e.events().publish(
        (symbol_short!("upgrade"), symbol_short!("admin")),
        (admin.clone(), new_wasm_hash.clone()),
    );
}

// ─── E04 — On-chain Execution Verifier ─────────────────────────────────
// New verifier-related events go here.

/// Emitted when a task's attached verifier rejects a proof (`verify` returned
/// `false`, or the call panicked). Distinct from `TaskExecuted`: the two are
/// mutually exclusive for a given `execute_task` call — a rejection emits
/// this and returns `KeeperError::VerificationFailed` without crediting the
/// keeper, transferring anything, or changing the task's status.
pub fn emit_verification_failed(e: &Env, task_id: u64, keeper: &Address) {
    e.events().publish(
        (symbol_short!("verfail"), symbol_short!("task")),
        (task_id, keeper.clone()),
    );
}

pub fn emit_verifier_attached(e: &Env, task_id: u64, verifier: &Address) {
    e.events().publish(
        (symbol_short!("vattach"), symbol_short!("task")),
        (task_id, verifier.clone()),
    );
}

pub fn emit_verifier_updated(
    e: &Env,
    task_id: u64,
    old_verifier: Option<Address>,
    new_verifier: Option<Address>,
) {
    e.events().publish(
        (symbol_short!("vupdate"), symbol_short!("task")),
        (task_id, old_verifier, new_verifier),
    );
}

// ─── E06 — Staking & Slashing (docs/STAKING_DESIGN.md) ─────────────────
// Staking state-transition events go here.

pub fn emit_stake_deposited(e: &Env, keeper: &Address, amount: i128, new_total: i128) {
    e.events().publish(
        (symbol_short!("stkdep"), symbol_short!("stake")),
        (keeper.clone(), amount, new_total),
    );
}

pub fn emit_unbond_initiated(e: &Env, keeper: &Address, amount: i128, unlock_ledger: u32) {
    e.events().publish(
        (symbol_short!("unbond"), symbol_short!("stake")),
        (keeper.clone(), amount, unlock_ledger),
    );
}

pub fn emit_stake_withdrawn(e: &Env, keeper: &Address, amount: i128) {
    e.events().publish(
        (symbol_short!("stkwd"), symbol_short!("stake")),
        (keeper.clone(), amount),
    );
}

pub fn emit_slashed(e: &Env, slash_id: u64, keeper: &Address, amount: i128, reason: &Symbol) {
    e.events().publish(
        (symbol_short!("slash"), symbol_short!("stake")),
        (slash_id, keeper.clone(), amount, reason.clone()),
    );
}

pub fn emit_min_stake_updated(e: &Env, old_min: i128, new_min: i128) {
    e.events().publish(
        (symbol_short!("minstk"), symbol_short!("admin")),
        (old_min, new_min),
    );
}

pub fn emit_slash_appeal_raised(e: &Env, slash_id: u64, keeper: &Address) {
    e.events().publish(
        (symbol_short!("appeal"), symbol_short!("stake")),
        (slash_id, keeper.clone()),
    );
}

pub fn emit_slash_appeal_resolved(e: &Env, slash_id: u64, upheld: bool) {
    e.events().publish(
        (symbol_short!("resolve"), symbol_short!("stake")),
        (slash_id, upheld),
    );
}

// ─── E06 — Execution dispute window (docs/STAKING_DESIGN.md §4.2) ──────

pub fn emit_dispute_window_updated(e: &Env, old_ledgers: u32, new_ledgers: u32) {
    e.events().publish(
        (symbol_short!("disptwin"), symbol_short!("admin")),
        (old_ledgers, new_ledgers),
    );
}

pub fn emit_execution_disputed(e: &Env, task_id: u64, keeper: &Address) {
    e.events().publish(
        (symbol_short!("exdisp"), symbol_short!("task")),
        (task_id, keeper.clone()),
    );
}

pub fn emit_execution_dispute_resolved(e: &Env, task_id: u64, upheld: bool) {
    e.events().publish(
        (symbol_short!("exresolv"), symbol_short!("task")),
        (task_id, upheld),
    );
}

pub fn emit_rewards_finalized(e: &Env, keeper: &Address, task_id: u64, amount: i128) {
    e.events().publish(
        (symbol_short!("finalize"), symbol_short!("reward")),
        (keeper.clone(), task_id, amount),
    );
}

// ─── E07 — Keeper Reputation ───────────────────────────────────────────
// New reputation events go here.

pub fn emit_reputation_floor_updated(e: &Env, old_floor_bps: u32, new_floor_bps: u32) {
    e.events().publish(
        (symbol_short!("repfloor"), symbol_short!("admin")),
        (old_floor_bps, new_floor_bps),
    );
}

// ─── E08 — Admin Transfer (issue #1005) ────────────────────────────────

pub fn emit_admin_propose_pending(e: &Env, admin: &Address, pending: &Address) {
    e.events().publish(
        (symbol_short!("admin"), symbol_short!("prop")),
        (admin.clone(), pending.clone()),
    );
}

pub fn emit_admin_transfer_cancelled(e: &Env, admin: &Address) {
    e.events().publish(
        (symbol_short!("admin"), symbol_short!("cancel")),
        (admin.clone(),),
// ─── E11 — Oracle Integration ──────────────────────────────────────────
// Oracle-backed task condition events go here.

/// Emitted when a task's oracle price condition is set or updated.
/// Contains the oracle address, asset identifier, and price threshold.
pub fn emit_oracle_price_condition_set(
    e: &Env,
    task_id: u64,
    oracle: &Address,
    asset: &Symbol,
    threshold: i128,
) {
    e.events().publish(
        (symbol_short!("oracond"), symbol_short!("task")),
        (task_id, oracle.clone(), asset.clone(), threshold),
    );
}
