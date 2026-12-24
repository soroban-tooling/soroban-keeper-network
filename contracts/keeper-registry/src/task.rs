//! Task lifecycle: registration, funding, claiming, execution, and the two
//! refund paths (owner cancel and permissionless expiry).
//!
//! `register_task`'s arity (owner, task_type, calldata, reward, deadline,
//! ttl_ledgers, lock_ledgers, verifier, condition) is inherent to the ABI:
//! every field is a distinct scalar a caller must supply, and a params struct
//! would just move them without improving anything. The allow below is
//! module-level, not on the function itself, because `#[contractimpl]`
//! generates its spec entry and client method as sibling items in this module,
//! not nested inside the `impl` block, so a function- or impl-level attribute
//! does not cover them.
//! ttl_ledgers, lock_ledgers, verifier, condition) is inherent to the ABI: every field is
//! a distinct scalar a caller must supply, and a params struct would just move
//! them without improving anything. The allow below is module-level, not on
//! the function itself, because `#[contractimpl]` generates its spec entry
//! and client method as sibling items in this module, not nested inside the
//! `impl` block, so a function- or impl-level attribute does not cover them.
#![allow(clippy::too_many_arguments)]

use soroban_sdk::{contractimpl, Address, Bytes, Env};

use crate::constants::*;
use crate::errors::KeeperError;
use crate::events::*;
use crate::internal::*;
use crate::reputation::{record_missed_claim, record_success, require_reputation_floor};
use crate::types::{DataKey, Task, TaskStatus, TaskType};
use crate::verifier::KeeperVerifierClient;
use crate::TaskConditionClient;
use crate::{KeeperRegistry, KeeperRegistryArgs, KeeperRegistryClient};

#[contractimpl]
impl KeeperRegistry {
    // ── register_task ────────────────────────────────────────────────────────
    //
    // Fully implemented. Any dApp or wallet calls this to post a task.
    // The reward is escrowed in this contract immediately on registration.
    //
    // Arguments:
    //   owner        — address funding the task (must auth)
    //   task_type    — classification (Liquidation, OraclePricePush, …)
    //   calldata     — encoded params the keeper uses to build the target
    //                  call; capped at MAX_CALLDATA_LEN bytes, rejected with
    //                  CalldataTooLarge otherwise
    //   reward       — XLM stroops escrowed as bounty
    //   deadline     — unix timestamp after which the task expires
    //   ttl_ledgers  — how long to keep the storage entry alive; must be at
    //                  least `MIN_TTL_LEDGERS`
    //   lock_ledgers — ledgers the claimer holds exclusive rights; must be in
    //                  `[MIN_LOCK_LEDGERS, MAX_LOCK_LEDGERS]`
    //   verifier     — optional on-chain proof verifier (docs/VERIFIER_DESIGN.md).
    //                  `None` behaves exactly as before this parameter existed;
    //                  `Some(addr)` is stored on the task but does not change
    //                  this function's own behavior — only `execute_task`
    //                  consumes it. Any address is accepted (verifiers are
    //                  permissionless).
    //   condition    — optional pre-claim predicate implementing
    //                  `ITaskCondition::is_met(task_id)` (evaluated only in
    //                  `claim_task`). `None` preserves the original path;
    //                  `Some(addr)` is stored on the task and is permissionless
    //                  (any address is accepted). False or failed evaluation
    //                  leaves the task Pending and returns `ConditionNotMet`.
    //
    // Returns the new task_id.

    pub fn register_task(
        e: Env,
        owner: Address,
        task_type: TaskType,
        calldata: Bytes,
        reward: i128,
        deadline: u64,
        ttl_ledgers: u32,
        lock_ledgers: u32,
        verifier: Option<Address>,
        condition: Option<Address>,
    ) -> Result<u64, KeeperError> {
        require_not_paused(&e)?;
        owner.require_auth();

        validate_task_params(
            &e,
            reward,
            min_reward_floor(&e),
            deadline,
            calldata.len(),
            ttl_ledgers,
            lock_ledgers,
            &condition,
        )?;

        bump_instance(&e);

        // Escrow the reward from the owner into this contract.
        reward_token(&e)?.transfer(&owner, &e.current_contract_address(), &reward);

        let task_id = next_task_id(&e);
        let task = Task {
            owner: owner.clone(),
            task_type,
            calldata,
            reward,
            deadline,
            ttl_ledgers,
            status: TaskStatus::Pending,

            claimer: None,
            claim_ledger: None,
            lock_ledgers,
            verifier,
            condition: condition.clone(),
        };
        save_task(&e, task_id, &task);
        emit_task_registered(&e, task_id, &owner, reward, deadline, condition);

        Ok(task_id)
    }
    // ── increase_reward ──────────────────────────────────────────────────────
    //
    // The owner tops up the bounty on a task that hasn't finished yet (Pending
    // or Claimed) to attract keepers. The extra amount is escrowed immediately.

    pub fn increase_reward(
        e: Env,
        owner: Address,
        task_id: u64,
        additional: i128,
    ) -> Result<(), KeeperError> {
        require_not_paused(&e)?;
        owner.require_auth();

        if additional <= 0 {
            return Err(KeeperError::InvalidReward);
        }
        let mut task = load_task(&e, task_id)?;
        if task.owner != owner {
            return Err(KeeperError::NotTaskOwner);
        }
        match task.status {
            TaskStatus::Pending | TaskStatus::Claimed => {}
            _ => return Err(KeeperError::InvalidTaskStatus),
        }
        if e.ledger().timestamp() >= task.deadline {
            return Err(KeeperError::DeadlinePassed);
        }

        task.reward = task
            .reward
            .checked_add(additional)
            .ok_or(KeeperError::ArithmeticOverflow)?;
        bump_instance(&e);
        save_task(&e, task_id, &task);
        reward_token(&e)?.transfer(&owner, &e.current_contract_address(), &additional);

        emit_reward_increased(&e, task_id, task.reward);
        Ok(())
    }
    // ── extend_deadline ──────────────────────────────────────────────────────
    //
    // The owner pushes out the deadline on an unfinished task so keepers have
    // more time. The new deadline must be strictly later than the current one.

    pub fn extend_deadline(
        e: Env,
        owner: Address,
        task_id: u64,
        new_deadline: u64,
    ) -> Result<(), KeeperError> {
        require_not_paused(&e)?;
        owner.require_auth();

        let mut task = load_task(&e, task_id)?;
        if task.owner != owner {
            return Err(KeeperError::NotTaskOwner);
        }
        match task.status {
            TaskStatus::Pending | TaskStatus::Claimed => {}
            _ => return Err(KeeperError::InvalidTaskStatus),
        }
        if new_deadline <= task.deadline || new_deadline <= e.ledger().timestamp() {
            return Err(KeeperError::DeadlinePassed);
        }

        let req_ttl = required_ttl_ledgers(&e, new_deadline);
        let req_ttl_u32 = u32::try_from(req_ttl).map_err(|_| KeeperError::ArithmeticOverflow)?;

        bump_instance(&e);
        task.deadline = new_deadline;
        task.ttl_ledgers = task.ttl_ledgers.max(req_ttl_u32);
        save_task(&e, task_id, &task);

        emit_deadline_extended(&e, task_id, new_deadline);
        Ok(())
    }
    // ── update_verifier ──────────────────────────────────────────────────────
    //
    // The owner sets or clears the attached verifier address before a task is
    // claimed. Restricted strictly to `Pending` status to prevent griefing.

    pub fn update_verifier(
        e: Env,
        owner: Address,
        task_id: u64,
        new_verifier: Option<Address>,
    ) -> Result<(), KeeperError> {
        require_not_paused(&e)?;
        owner.require_auth();

        let mut task = load_task(&e, task_id)?;
        if task.owner != owner {
            return Err(KeeperError::NotTaskOwner);
        }
        if task.status != TaskStatus::Pending {
            return Err(KeeperError::InvalidTaskStatus);
        }

        let old_verifier = task.verifier.clone();
        bump_instance(&e);
        task.verifier = new_verifier.clone();
        save_task(&e, task_id, &task);

        emit_verifier_updated(&e, task_id, old_verifier, new_verifier);
        Ok(())
    }
    // ── claim_task ───────────────────────────────────────────────────────────
    //
    // Permissionless first-come-first-served claiming. A Pending task may be
    // claimed by anyone; a Claimed task may be re-claimed only after its
    // previous claimer's lock window has elapsed (see `lock_expired`), which
    // stops a keeper from squatting on a task it never intends to execute.
    //
    // If the admin has set a reputation floor (`set_reputation_floor`), a
    // keeper whose stored score is below it is rejected with
    // `ReputationBelowFloor`. The check runs after the task-state checks, so
    // that error always means "claimable, but not by you", and before any
    // write, so a rejected claim records nothing against the previous claimer.
    //
    // ── Condition Resource Cost (docs/TASK_CONDITIONS_DESIGN.md §3) ────────
    //
    // When a task carries an optional condition (E10), claim_task calls it to
    // check whether the underlying off-chain trigger is satisfied. The calling
    // keeper bears the FULL resource cost of the condition sub-call:
    //
    // 1. **Cost Bearer:** The claiming keeper's transaction pays for all CPU,
    //    memory, and storage operations incurred by the condition contract.
    //    If the condition is expensive or intentionally resource-intensive,
    //    the keeper may discover after submission that the claim cost far
    //    exceeds expectation, turning a seemingly profitable task into a net
    //    loss.
    //
    // 2. **Resource Budget Caps:** Soroban does NOT expose any mechanism to
    //    cap sub-call resource consumption from the caller's side. Unlike
    //    Ethereum's EVM (which supports gas stipends like `call{gas: g}()`),
    //    Soroban shares a monolithic transaction budget across all sub-calls.
    //    If a condition exhausts the transaction's budget, the entire tx fails.
    //
    // 3. **Pre-Claim Simulation (Keeper-Bot Strategy):**
    //    A keeper bot MUST simulate the condition via `simulateTransaction`
    //    BEFORE submitting claim_task. Recommended workflow:
    //
    //    a. Fetch the task via get_task; if task.condition is None, proceed.
    //    b. If task.condition is Some(addr):
    //       - Simulate ITaskCondition::is_met(task_id) against addr.
    //       - Record the simulated CPU/memory cost and boolean outcome.
    //    c. If is_met returns false, do not claim; condition not met yet.
    //    d. If is_met returns true:
    //       - Calculate: claim_cost = base_claim_tx_cost + condition_sim_cost.
    //       - Only claim if: task.reward >= claim_cost + off_chain_cost + margin.
    //    e. If simulated is_met panics or times out, treat as high-risk
    //       and skip or apply stricter validation thresholds.
    //
    // 4. **Panic Isolation:**
    //    If the condition panics (a sign the contract is broken or malicious),
    //    claim_task catches the panic via try_is_met, returns
    //    ConditionNotMet, and leaves the task Pending and retryable.
    //    The transaction does NOT abort; the keeper is free to retry later
    //    or wait for the deadline and call expire_task to recover escrow.
    //
    // 5. **Keeper-Bot Task-Selection Requirements (Epic E15):**
    //    Any keeper-bot task-selection logic must:
    //    - Inspect task.condition on every TaskRegistered event discovery.
    //    - Build or reference a local allowlist/catalog of known-safe
    //      conditions with benchmarked costs.
    //    - Reject unknown or expensive conditions unless explicitly
    //      allowlisted or the reward is sufficiently large (e.g., 3x cost).
    //    - Simulate the condition pre-claim to confirm it returns true
    //      and costs less than a threshold before attempting to claim.

    pub fn claim_task(e: Env, keeper: Address, task_id: u64) -> Result<(), KeeperError> {
        require_not_paused(&e)?;
        keeper.require_auth();

        // E06 (docs/STAKING_DESIGN.md §6): opt-in minimum stake to claim.
        // Defaults to 0 (no requirement) until an admin configures
        // otherwise via `set_min_stake`, mirroring `min_reward`'s posture
        // on the task side.
        let min_stake = min_stake_floor(&e);
        if min_stake > 0 && keeper_stake_of(&e, &keeper) < min_stake {
            return Err(KeeperError::MinStakeNotMet);
        }

        let mut task = load_task(&e, task_id)?;

        if e.ledger().timestamp() >= task.deadline {
            return Err(KeeperError::DeadlinePassed);
        }

        let missed_claimer = match task.status {
            TaskStatus::Pending => None,
            TaskStatus::Claimed => {
                // Only allow a takeover once the current lock has expired.
                if !lock_expired(&e, &task) {
                    return Err(KeeperError::LockPeriodActive);
                }
                task.claimer.clone()
            }
            _ => return Err(KeeperError::InvalidTaskStatus),
        };
        require_reputation_floor(&e, &keeper)?;

        if let Some(condition) = task.condition.clone() {
            let is_met = matches!(
                TaskConditionClient::new(&e, &condition).try_is_met(&task_id),
                Ok(Ok(true))
            );
            if !is_met {
                emit_condition_not_met(&e, task_id, &condition);
                return Err(KeeperError::ConditionNotMet);
            }
        }

        bump_instance(&e);
        if let Some(missed) = &missed_claimer {
            // Skip reputation accounting for self-claim takeovers (missed == task.owner)
            if missed != &task.owner {
                record_missed_claim(&e, missed);
            }
        }
        task.status = TaskStatus::Claimed;
        task.claimer = Some(keeper.clone());
        task.claim_ledger = Some(e.ledger().sequence());
        save_task(&e, task_id, &task);

        emit_task_claimed(&e, task_id, &keeper);
        Ok(())
    }
    // ── execute_task ─────────────────────────────────────────────────────────
    //
    // The claiming keeper submits proof that it performed the off-chain action
    // and is credited its share of the escrowed reward. The protocol fee stays
    // in the contract (later swept by admin via `sweep_fees`). The reward is
    // credited to an internal balance rather than transferred out here so the
    // keeper controls when it pays the withdrawal transfer cost.
    //
    // If the task has a `verifier` attached (docs/VERIFIER_DESIGN.md), it is
    // called before any of the above: a rejection (explicit `false` or a
    // panic) returns `KeeperError::VerificationFailed` with the task left
    // exactly as it was (still `Claimed`, nothing credited or transferred).
    // With no verifier attached, proof handling is unchanged from the MVP:
    //
    // The proof is emitted in `TaskExecuted` (not just logged) so it is
    // publicly recoverable off-chain — this MVP trusts the claimer to submit
    // it (see README's Known Design Decisions), and that trade-off only holds
    // if a keeper submitting garbage can be identified after the fact. Its
    // size is bounded by `MAX_PROOF_LEN` since event data is charged against
    // the paying keeper's transaction resource budget.
    //
    // ── Distinction: Conditions vs Verifiers ─────────────────────────────
    //
    // **Conditions (E10, claim-time gate):** Optional check evaluating whether
    // the task's underlying reason (e.g., price > threshold) is true, gating
    // whether a keeper can even claim. Called in claim_task. Expensive
    // conditions can grief claiming attempts (cost borne by every attempted
    // claimer). Documented in docs/TASK_CONDITIONS_DESIGN.md §3.
    //
    // **Verifiers (E04, execution-time gate):** Optional check validating that
    // a keeper's submitted proof is valid, gating reward crediting. Called in
    // execute_task. Expensive verifiers cost only the claiming keeper who
    // actually executes (one verified attempt per claimed task). Documented in
    // docs/VERIFIER_DESIGN.md §3.
    //
    // Both are optional, independent, and orthogonal. A task can have:
    // - Neither: today's MVP behavior (no condition, no verifier).
    // - Condition only: keeper must pass condition to claim; proof trusted.
    // - Verifier only: keeper claims freely; proof must pass verifier.
    // - Both: keeper must pass condition to claim AND verifier to get paid.
    //
    // Verifier resource cost note: When an `IKeeperVerifier` is attached to
    // a task (E04), the calling keeper pays for the full gas/resource cost
    // of the verifier sub-call. Soroban does not support caller-side sub-call
    // budget caps; keepers should simulate the verifier (`verify`) pre-claim
    // to estimate resource cost before committing to a claim (see
    // `docs/VERIFIER_DESIGN.md` §3).

    pub fn execute_task(
        e: Env,
        keeper: Address,
        task_id: u64,
        proof: Bytes,
    ) -> Result<(), KeeperError> {
        require_not_paused(&e)?;
        keeper.require_auth();

        if proof.len() > MAX_PROOF_LEN {
            return Err(KeeperError::ProofTooLarge);
        }

        let mut task = load_task(&e, task_id)?;

        if task.status != TaskStatus::Claimed {
            return Err(KeeperError::InvalidTaskStatus);
        }
        // Only the keeper that currently holds the claim may execute.
        if task.claimer.as_ref() != Some(&keeper) {
            return Err(KeeperError::NotTaskClaimer);
        }
        if e.ledger().timestamp() >= task.deadline {
            return Err(KeeperError::DeadlinePassed);
        }

        // Verifier gate (docs/VERIFIER_DESIGN.md §1-2): `None` is the
        // unchanged wave-1 MVP path. `Some(addr)` must approve before any
        // state changes below — `try_verify` catches a callee panic the same
        // way an explicit `false` is handled, so a broken or malicious
        // verifier can only ever cause this typed rejection, never abort the
        // transaction or brick the task (it stays `Claimed` and retryable,
        // or falls back to `expire_task` at the deadline).
        if let Some(verifier) = task.verifier.clone() {
            let approved = matches!(
                KeeperVerifierClient::new(&e, &verifier).try_verify(&task_id, &keeper, &proof),
                Ok(Ok(true))
            );
            if !approved {
                emit_verification_failed(&e, task_id, &keeper);
                return Err(KeeperError::VerificationFailed);
            }
        }

        bump_instance(&e);
        let (keeper_net, fee) = split_reward(task.reward, fee_bps(&e))?;

        // E06 execution dispute window (docs/STAKING_DESIGN.md §4.2): when
        // disabled (the default), this is exactly the unmodified wave-1 MVP
        // path — credit_keeper writes directly into the immediately-
        // withdrawable KeeperReward balance. When enabled, the credit is
        // held as a PendingCredit instead; withdraw_rewards finalizes it
        // into KeeperReward once its unlock_ledger passes undisputed.
        let window = dispute_window_ledgers(&e);
        if window > 0 {
            // A full pending list is finalized first by the helper; emit an
            // event for each credit that moved into KeeperReward as a result.
            let finalized = add_pending_credit(&e, &keeper, task_id, keeper_net, window)?;
            for (finalized_id, amount) in finalized.iter() {
                emit_rewards_finalized(&e, &keeper, finalized_id, amount);
            }
        } else {
            credit_keeper(&e, &keeper, keeper_net)?;
        }
        accrue_fee(&e, fee)?;
        // Skip reputation accounting for self-executed tasks (keeper == task.owner)
        if keeper != task.owner {
            record_success(&e, &keeper);
        }

        task.status = TaskStatus::Executed;
        save_task(&e, task_id, &task);

        emit_task_executed(&e, task_id, &keeper, keeper_net, &proof);
        Ok(())
    }
    // ── cancel_task ──────────────────────────────────────────────────────────
    //
    // The owner reclaims a task. Pending tasks can be cancelled immediately.
    // Claimed tasks can also be cancelled by the owner once the claimer's lock
    // period has expired (`lock_expired(&e, &task) == true`), so a keeper that
    // has started work has exclusive time to execute before escrow can be pulled.

    pub fn cancel_task(e: Env, owner: Address, task_id: u64) -> Result<(), KeeperError> {
        owner.require_auth();

        let mut task = load_task(&e, task_id)?;
        if task.owner != owner {
            return Err(KeeperError::NotTaskOwner);
        }
        match task.status {
            TaskStatus::Pending => {}
            TaskStatus::Claimed => {
                if !lock_expired(&e, &task) {
                    return Err(KeeperError::LockPeriodActive);
                }
            }
            _ => return Err(KeeperError::InvalidTaskStatus),
        }

        bump_instance(&e);
        // Effects before interaction: a re-entrant cancel must find the task
        // already Cancelled and be rejected by the status guard above.
        let refund = task.reward;
        
        // Record missed claim for the previous claimer (unless it's the owner)
        if let Some(claimer) = &task.claimer {
            if claimer != &task.owner {
                record_missed_claim(&e, claimer);
            }
        }
        
        task.status = TaskStatus::Cancelled;
        save_task(&e, task_id, &task);

        reward_token(&e)?.transfer(&e.current_contract_address(), &owner, &refund);

        emit_task_cancelled(&e, task_id, &owner);
        Ok(())
    }
    // ── expire_task ──────────────────────────────────────────────────────────
    //
    // Permissionless deadline enforcement: once a task's deadline has passed
    // without execution, anyone may call this to return the escrow to the owner.
    // It is intentionally callable by any address (not just the owner) so a
    // stuck task can always be unwound and its funds recovered — a keeper bot
    // can even do this as a courtesy while scanning.

    pub fn expire_task(e: Env, task_id: u64) -> Result<(), KeeperError> {
        let mut task = load_task(&e, task_id)?;

        match task.status {
            TaskStatus::Pending | TaskStatus::Claimed => {}
            _ => return Err(KeeperError::InvalidTaskStatus),
        }
        if e.ledger().timestamp() < task.deadline {
            return Err(KeeperError::DeadlineNotPassed);
        }

        let refund = task.reward;
        let owner = task.owner.clone();

        // Effects before interaction: a re-entrant call for the same task_id
        // now sees status Expired and is rejected by the guard above, so the
        // refund can never be paid twice out of the contract's pooled escrow.
        bump_instance(&e);
        
        // Record missed claim for the previous claimer (unless it's the owner)
        if let Some(claimer) = &task.claimer {
            if claimer != &task.owner {
                record_missed_claim(&e, claimer);
            }
        }
        
        task.status = TaskStatus::Expired;
        save_task(&e, task_id, &task);

        reward_token(&e)?.transfer(&e.current_contract_address(), &owner, &refund);

        emit_task_expired(&e, task_id);
        Ok(())
    }
    // ── withdraw_rewards ─────────────────────────────────────────────────────
    //
    // A keeper pulls its accumulated balance. Follows checks-effects-
    // interactions: the stored balance is zeroed BEFORE the token transfer, so
    // even a malicious reward token that re-enters cannot double-spend the
    // balance. Returns the amount withdrawn.
    //
    // E06 (docs/STAKING_DESIGN.md §4.2): first finalizes any of the keeper's
    // execute_task credits whose dispute window has elapsed undisputed —
    // exactly a no-op when the dispute window is disabled (the default),
    // since there are never any pending credits to finalize in that case.
    // Then proceeds against KeeperReward exactly as before this feature
    // existed.

    pub fn withdraw_rewards(e: Env, keeper: Address) -> Result<i128, KeeperError> {
        keeper.require_auth();

        let finalized = finalize_rewards(&e, &keeper)?;
        for (task_id, amount) in finalized.iter() {
            emit_rewards_finalized(&e, &keeper, task_id, amount);
        }

        let key = DataKey::KeeperReward(keeper.clone());
        let balance: i128 = e.storage().persistent().get(&key).unwrap_or(0);
        if balance <= 0 {
            return Err(KeeperError::NoRewardsAvailable);
        }

        bump_instance(&e);
        // Effects before interaction.
        // Issue #1003: remove the entry instead of setting to 0 to avoid ledger bloat
        // Effects before interaction. Remove the entry rather than storing 0
        // so a fully withdrawn keeper does not retain an empty persistent slot.
        e.storage().persistent().remove(&key);
        reward_token(&e)?.transfer(&e.current_contract_address(), &keeper, &balance);

        emit_rewards_withdrawn(&e, &keeper, balance);
        Ok(balance)
    }

    // ── renew_task_ttl ───────────────────────────────────────────────────────
    //
    // Permissionless: any caller can extend the instance and persistent TTL of
    // an active (`Pending` or `Claimed`) task without altering any task fields.
    // Terminal tasks are rejected with `InvalidTaskStatus`.

    pub fn renew_task_ttl(e: Env, task_id: u64) -> Result<(), KeeperError> {
        let task = load_task(&e, task_id)?;
        match task.status {
            TaskStatus::Pending | TaskStatus::Claimed => {}
            _ => return Err(KeeperError::InvalidTaskStatus),
        }

        bump_instance(&e);
        e.storage().persistent().extend_ttl(
            &DataKey::Task(task_id),
            task.ttl_ledgers,
            task.ttl_ledgers,
        );
        Ok(())
    }
}
