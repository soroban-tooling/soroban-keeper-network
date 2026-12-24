//! Administrative entry points: configuration, the pause switch, fee and
//! treasury control, and the upgrade hook.

use soroban_sdk::{contractimpl, Address, BytesN, Env};

use crate::constants::MAX_REPUTATION_FLOOR_BPS;
use crate::errors::KeeperError;
use crate::events::*;
use crate::internal::*;
use crate::reputation::reputation_floor_bps;
use crate::types::DataKey;
use crate::{KeeperRegistry, KeeperRegistryArgs, KeeperRegistryClient};

#[contractimpl]
impl KeeperRegistry {
    // ── initialize ───────────────────────────────────────────────────────────
    //
    // Fully implemented. Call once after deployment.
    //
    // Arguments:
    //   admin        — address that controls admin functions
    //   reward_token — SAC / XLM token contract address used for escrow
    //   fee_bps      — platform fee in basis points (e.g. 300 = 3%)

    pub fn initialize(
        e: Env,
        admin: Address,
        reward_token: Address,
        fee_bps: u32,
    ) -> Result<(), KeeperError> {
        if e.storage().instance().has(&DataKey::Admin) {
            return Err(KeeperError::AlreadyInitialized);
        }
        if fee_bps > 10_000 {
            return Err(KeeperError::InvalidFeeBps);
        }
        admin.require_auth();

        e.storage().instance().set(&DataKey::Admin, &admin);
        e.storage()
            .instance()
            .set(&DataKey::RewardToken, &reward_token);
        e.storage().instance().set(&DataKey::FeeBps, &fee_bps);
        e.storage().instance().set(&DataKey::Paused, &false);
        e.storage().instance().set(&DataKey::TaskCounter, &0u64);
        bump_instance(&e);

        emit_initialized(&e, &admin, &reward_token, fee_bps);
        Ok(())
    }

    // ── pause / unpause ───────────────────────────────────────────────────────
    //
    // Admin emergency circuit breaker. The rule of thumb: anything that opens
    // new exposure (new escrow, new claims, new execution payouts) is blocked;
    // anything that only lets value flow back out to whoever already owns it
    // stays open, so an incident response can never itself become a fund
    // freeze. Read-only views are never gated.
    //
    // Verified against `require_not_paused(&e)?` (or its absence) at the top
    // of each function, current as of the pause-policy-matrix test suite in
    // `test.rs` (`test_pause_policy_matrix_entry_point_by_entry_point` et al.)
    // — that test is the source of truth if this table and the code ever
    // drift apart again.
    //
    // | Entry point       | While paused | Why                                   |
    // |--------------------|-------------|----------------------------------------|
    // | `register_task`    | BLOCKED     | opens new escrow exposure              |
    // | `batch_register_`  | BLOCKED     | same, N times over — follows           |
    // | `tasks`            |             | `register_task` exactly                |
    // | `claim_task`       | BLOCKED     | opens new keeper exposure              |
    // | `execute_task`     | BLOCKED     | pays out new rewards                   |
    // | `increase_reward`  | BLOCKED     | opens new escrow exposure              |
    // | `extend_deadline`  | BLOCKED     | stops deadline from being moved on a   |
    // |                    |             | paused task, which could otherwise     |
    // |                    |             | re-open it to interaction when the     |
    // |                    |             | intent of pause is to freeze activity. |
    // | `cancel_task`      | allowed     | owner reclaiming pending-task escrow;  |
    // |                    |             | liveness, not new exposure             |
    // | `expire_task`      | allowed     | permissionless fund recovery           |
    // | `withdraw_rewards` | allowed     | keeper pulling already-earned balance  |
    // | `stake_deposit`    | BLOCKED     | opens new keeper exposure              |
    // | `initiate_unbond`  | BLOCKED     | calls `require_not_paused`; an earlier |
    // |                    |             | version of this table said "allowed",  |
    // |                    |             | which did not match the code. See      |
    // |                    |             | docs/ACCESS_CONTROL.md (issue #735)    |
    // | `withdraw_stake`   | allowed     | keeper pulling already-owned funds     |
    // | `slash`            | allowed     | admin action; never gated              |
    // | read-only views    | allowed     | side-effect-free, never gated          |
    //
    // `set_fee_bps`/`set_min_reward`/`set_reputation_floor`/`transfer_admin`/
    // `upgrade`/`sweep_fees`/`slash` are admin-only (`require_admin`) and were never in
    // scope for the pause gate at all — pausing doesn't restrict what the admin
    // itself can do.

    pub fn pause(e: Env, admin: Address) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        bump_instance(&e);
        e.storage().instance().set(&DataKey::Paused, &true);
        emit_paused(&e, true);
        Ok(())
    }
    pub fn unpause(e: Env, admin: Address) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        bump_instance(&e);
        e.storage().instance().set(&DataKey::Paused, &false);
        emit_paused(&e, false);
        Ok(())
    }
    // ── set_fee_bps ───────────────────────────────────────────────────────────
    //
    // Admin adjusts the platform fee. The new rate only affects tasks executed
    // after this call; already-accrued fees are unaffected.

    pub fn set_fee_bps(e: Env, admin: Address, new_bps: u32) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        if new_bps > 10_000 {
            return Err(KeeperError::InvalidFeeBps);
        }
        bump_instance(&e);
        let old_bps = fee_bps(&e);
        e.storage().instance().set(&DataKey::FeeBps, &new_bps);
        emit_fee_updated(&e, old_bps, new_bps);
        Ok(())
    }
    // ── set_min_reward ────────────────────────────────────────────────────────
    //
    // Admin sets the minimum reward a task may be registered with. Existing
    // tasks are unaffected; only future registrations are validated.

    pub fn set_min_reward(e: Env, admin: Address, min_reward: i128) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        if min_reward < 0 {
            return Err(KeeperError::InvalidReward);
        }
        bump_instance(&e);
        let old_min: i128 = min_reward_floor(&e);
        e.storage().instance().set(&DataKey::MinReward, &min_reward);
        emit_min_reward_updated(&e, old_min, min_reward);
        Ok(())
    }
    // ── set_reputation_floor ──────────────────────────────────────────────────
    //
    // Admin sets the minimum stored reputation score, in basis points, a keeper
    // needs to claim a task (see `reputation::require_reputation_floor`). `0`,
    // the default, disables the check. Only future claims are affected; an
    // existing claim is never revoked.

    pub fn set_reputation_floor(e: Env, admin: Address, floor_bps: u32) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        if floor_bps > MAX_REPUTATION_FLOOR_BPS {
            return Err(KeeperError::InvalidReputationFloor);
        }
        bump_instance(&e);
        let old_floor = reputation_floor_bps(&e);
        e.storage()
            .instance()
            .set(&DataKey::ReputationFloor, &floor_bps);
        emit_reputation_floor_updated(&e, old_floor, floor_bps);
        Ok(())
    }
    // ── transfer_admin ────────────────────────────────────────────────────────
    //
    // Hands the admin role to a new address. Both the current admin and the
    // incoming admin must authorize, so the role can never be transferred to an
    // address that has not consented to take it (no accidental lock-out).
    //
    // DEPRECATED in favor of two-step transfer (propose_admin + accept_admin).
    // This function still works exactly as before for backward compatibility,
    // but new code should use the two-step flow for better multi-sig safety.

    pub fn transfer_admin(e: Env, admin: Address, new_admin: Address) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        new_admin.require_auth();
        bump_instance(&e);
        
        // Clear any stale pending proposal so it cannot be accepted later
        e.storage().instance().remove(&DataKey::PendingAdmin);
        
        e.storage().instance().set(&DataKey::Admin, &new_admin);
        emit_admin_transferred(&e, &admin, &new_admin);
        Ok(())
    }

    // ── propose_admin ─────────────────────────────────────────────────────────
    //
    // Two-step admin transfer (issue #1005): current admin proposes a new admin.
    // The new admin must then call accept_admin to complete the transfer.
    // This prevents accidents in multi-sig wallets and DAO governance migrations.

    pub fn propose_admin(e: Env, admin: Address, pending_admin: Address) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        bump_instance(&e);
        e.storage().instance().set(&DataKey::PendingAdmin, &pending_admin);
        emit_admin_propose_pending(&e, &admin, &pending_admin);
        Ok(())
    }

    // ── accept_admin ──────────────────────────────────────────────────────────
    //
    // Second step of two-step transfer: the pending admin accepts and becomes
    // the new admin. Requires the pending admin's own authorization.
    // If no pending admin is set or the caller doesn't match, returns NoPendingAdmin.

    pub fn accept_admin(e: Env, pending_admin: Address) -> Result<(), KeeperError> {
        let stored_pending: Option<Address> = e.storage().instance().get(&DataKey::PendingAdmin);
        let expected = stored_pending.ok_or(KeeperError::NoPendingAdmin)?;
        
        if pending_admin != expected {
            return Err(KeeperError::NoPendingAdmin);
        }
        
        pending_admin.require_auth();
        bump_instance(&e);
        
    // ── two-step admin transfer ───────────────────────────────────────────────
    //
    // A DAO or multisig cannot always gather the current and incoming admin's
    // signatures in one transaction. propose_admin records the successor,
    // accept_admin moves the role once the successor authorizes, and
    // cancel_admin_transfer lets the current admin withdraw a stale proposal.

    pub fn propose_admin(
        e: Env,
        admin: Address,
        pending_admin: Address,
    ) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        bump_instance(&e);
        e.storage()
            .instance()
            .set(&DataKey::PendingAdmin, &pending_admin);
        emit_admin_transfer_proposed(&e, &admin, &pending_admin);
        Ok(())
    }

    pub fn accept_admin(e: Env, pending_admin: Address) -> Result<(), KeeperError> {
        let pending: Address = e
            .storage()
            .instance()
            .get(&DataKey::PendingAdmin)
            .ok_or(KeeperError::Unauthorized)?;
        if pending != pending_admin {
            return Err(KeeperError::Unauthorized);
        }
        pending_admin.require_auth();
        let old_admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(KeeperError::NotInitialized)?;
        
        e.storage().instance().set(&DataKey::Admin, &pending_admin);
        e.storage().instance().remove(&DataKey::PendingAdmin);
        
        bump_instance(&e);
        e.storage().instance().set(&DataKey::Admin, &pending_admin);
        e.storage().instance().remove(&DataKey::PendingAdmin);
        emit_admin_transferred(&e, &old_admin, &pending_admin);
        Ok(())
    }

    // ── cancel_admin_transfer ─────────────────────────────────────────────────
    //
    // Current admin can cancel a pending admin transfer before it's accepted.
    // Clears the PendingAdmin entry.

    pub fn cancel_admin_transfer(e: Env, admin: Address) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        bump_instance(&e);
        e.storage().instance().remove(&DataKey::PendingAdmin);
        emit_admin_transfer_cancelled(&e, &admin);
    pub fn cancel_admin_transfer(e: Env, admin: Address) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        let pending: Option<Address> = e.storage().instance().get(&DataKey::PendingAdmin);
        bump_instance(&e);
        e.storage().instance().remove(&DataKey::PendingAdmin);
        if let Some(pending_admin) = pending {
            emit_admin_transfer_cancelled(&e, &admin, &pending_admin);
        }
        Ok(())
    }
    // ── upgrade ───────────────────────────────────────────────────────────────
    //
    // Admin swaps the contract WASM for a new hash (already installed on-chain).
    // Storage layout is preserved across the upgrade.

    pub fn upgrade(e: Env, admin: Address, new_wasm_hash: BytesN<32>) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;
        bump_instance(&e);

        // Emitted *before* the wasm swap: once `update_current_contract_wasm`
        // runs, the rest of this invocation continues under the new code's
        // semantics, which we should not assume anything about. Emitting the
        // record first keeps it independent of whatever the new code does.
        emit_upgraded(&e, &admin, &new_wasm_hash);

        e.deployer()
            .update_current_contract_wasm(new_wasm_hash.clone());
        Ok(())
    }
    // ── sweep_fees ────────────────────────────────────────────────────────────
    //
    // Admin moves up to the accrued protocol fees to a treasury address. The
    // amount is checked against the FeesAccrued accumulator, so a sweep can
    // never dip into task escrow or keeper balances.
    //
    // E08 (docs/TREASURY_DESIGN.md §3): this stays a plain token transfer.
    // To route fees through the treasury contract (`contracts/treasury`),
    // the admin passes that contract's address as `treasury`; its
    // permissionless `distribute` then splits what arrived across the
    // configured recipients as a separate step. The registry never calls
    // into the treasury, so a treasury fault cannot fail a sweep or reach
    // task escrow, and this entry point's signature is unchanged.

    pub fn sweep_fees(
        e: Env,
        admin: Address,
        treasury: Address,
        amount: i128,
    ) -> Result<(), KeeperError> {
        require_admin(&e, &admin)?;

        if amount <= 0 {
            return Err(KeeperError::InvalidReward);
        }
        let token_addr: Address = e
            .storage()
            .instance()
            .get(&DataKey::RewardToken)
            .ok_or(KeeperError::NotInitialized)?;
        if treasury == e.current_contract_address() || treasury == token_addr {
            return Err(KeeperError::InvalidDestination);
        }
        let accrued: i128 = e
            .storage()
            .instance()
            .get(&DataKey::FeesAccrued)
            .unwrap_or(0);
        if amount > accrued {
            return Err(KeeperError::NoRewardsAvailable);
        }

        bump_instance(&e);
        // Effects before interaction.
        e.storage()
            .instance()
            .set(&DataKey::FeesAccrued, &(accrued - amount));
        reward_token(&e)?.transfer(&e.current_contract_address(), &treasury, &amount);

        let remaining = accrued - amount;
        emit_fees_swept(&e, &treasury, amount, remaining);
        Ok(())
    }
}
