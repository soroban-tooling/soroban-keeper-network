//! Distribution and withdrawal — the treasury's fund-moving entry points.

use soroban_sdk::{contractimpl, Address, Env, U256, Vec};

use crate::constants::*;
use crate::errors::TreasuryError;
use crate::events::*;
use crate::internal::*;
use crate::types::DataKey;
use crate::{Treasury, TreasuryArgs, TreasuryClient};

#[contractimpl]
impl Treasury {
    // ── distribute ───────────────────────────────────────────────────────────
    //
    // Permissionless: any caller may fund a distribution (mirrors
    // `register_task`'s permission model — the caller pays, not the admin).
    // `amount` is split pro-rata across every registered recipient's share of
    // the total shares currently registered, floor-rounded per recipient the
    // same way the registry's `split_reward` rounds fees down. Only the sum
    // actually credited is pulled from the caller — any rounding remainder
    // that floor division cannot allocate to a recipient is simply never
    // collected, rather than being pulled in and left stranded in the
    // contract.
    //
    // Blocked while paused: see the policy table on `pause`/`unpause` in
    // `admin.rs`.

    pub fn distribute(e: Env, caller: Address, amount: i128) -> Result<(), TreasuryError> {
        require_initialized(&e)?;
        require_not_paused(&e)?;
        if amount <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }
        caller.require_auth();

        let list = recipient_list(&e);
        if list.is_empty() {
            return Err(TreasuryError::NoRecipients);
        }

        let total_shares = total_shares(&e, &list)? as i128;
        if total_shares == 0 {
            return Err(TreasuryError::NoRecipients);
        }

        // Validate inputs before computation (issue #1015)
        if amount < 0 || total_shares <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }

        bump_instance(&e);

        // Effect before interaction: recipient balances (and the lifetime
        // total) are credited before the token is pulled in, so a reentrant
        // token callback during the transfer below can never observe a state
        // where funds moved but no recipient was credited.
        let mut credited_total: i128 = 0;
        let mut breakdown: Vec<(Address, i128)> = Vec::new(&e);
        
        // Use U256 for overflow-safe multiplication (issue #1015)
        let amount_u256 = U256::from_u128(amount as u128);
        let total_shares_u256 = U256::from_u128(total_shares as u128);
        
        for recipient in list.iter() {
            let shares = recipient_shares(&e, &recipient) as i128;
            if shares == 0 {
                continue;
            }
            
            // Compute (amount * shares) / total_shares using U256 to prevent overflow
            let shares_u256 = U256::from_u128(shares as u128);
            let product = amount_u256.checked_mul(&shares_u256)
                .ok_or(TreasuryError::ArithmeticOverflow)?;
            let share_amount_u256 = product.checked_div(&total_shares_u256)
                .ok_or(TreasuryError::ArithmeticOverflow)?;
            
            // Convert back to i128 with checked conversion
            // Since shares <= total_shares, result never exceeds amount
            let share_amount: i128 = share_amount_u256.try_into()
                .map_err(|_| TreasuryError::ArithmeticOverflow)?;
            
            // Every registered recipient appears in the breakdown, including
            // one whose floor-rounded share is zero, so the summary event is a
            // complete record of how this call's split was applied.
            breakdown.push_back((recipient.clone(), share_amount));
            if share_amount == 0 {
                continue;
            }
            credit_recipient(&e, &recipient, share_amount)?;
            credited_total = credited_total
                .checked_add(share_amount)
                .ok_or(TreasuryError::ArithmeticOverflow)?;
            let running_total = accrue_total_distributed(&e, share_amount)?;
            emit_distributed(&e, &recipient, share_amount, running_total);
        }

        if credited_total > 0 {
            reward_token(&e)?.transfer(&caller, &e.current_contract_address(), &credited_total);
        }

        emit_distribution(&e, &caller, amount, credited_total, &breakdown);
        Ok(())
    }

    // ── distribute_balance ───────────────────────────────────────────────────
    //
    // Permissionless: distributes unallocated tokens already held by the
    // treasury (e.g., swept from KeeperRegistry via `sweep_fees` or `slash`)
    // pro-rata across registered recipients. Because `TotalUnwithdrawn` is
    // incremented as each recipient is credited, repeated calls can never
    // double-credit already-allocated balances.

    pub fn distribute_balance(e: Env, caller: Address) -> Result<i128, TreasuryError> {
        require_not_paused(&e)?;
        caller.require_auth();

        let list = recipient_list(&e);
        if list.is_empty() {
            return Err(TreasuryError::NoRecipients);
        }

        let total_shares = total_shares(&e, &list)? as i128;
        if total_shares == 0 {
            return Err(TreasuryError::NoRecipients);
        }

        let token_balance = reward_token(&e)?.balance(&e.current_contract_address());
        let unallocated = token_balance.saturating_sub(total_unwithdrawn(&e));
        if unallocated <= 0 {
            return Err(TreasuryError::NoUnallocatedBalance);
        }

        bump_instance(&e);

        let mut credited_total: i128 = 0;
        let mut breakdown: Vec<(Address, i128)> = Vec::new(&e);
        for recipient in list.iter() {
            let shares = recipient_shares(&e, &recipient) as i128;
            if shares == 0 {
                continue;
            }
            let share_amount = unallocated
                .checked_mul(shares)
                .ok_or(TreasuryError::ArithmeticOverflow)?
                / total_shares;
            breakdown.push_back((recipient.clone(), share_amount));
            if share_amount == 0 {
                continue;
            }
            credit_recipient(&e, &recipient, share_amount)?;
            credited_total = credited_total
                .checked_add(share_amount)
                .ok_or(TreasuryError::ArithmeticOverflow)?;
            let running_total = accrue_total_distributed(&e, share_amount)?;
            emit_distributed(&e, &recipient, share_amount, running_total);
        }

        emit_balance_distributed(&e, &caller, unallocated, credited_total, &breakdown);
        Ok(credited_total)
    }

    // ── withdraw ─────────────────────────────────────────────────────────────
    //
    // A recipient pulls its accrued balance. CEI-safe: the balance is zeroed
    // before the token transfer, mirroring `withdraw_rewards` in the registry.
    // Never blocked by pause — fund recovery, not new exposure.

    pub fn withdraw(e: Env, recipient: Address) -> Result<i128, TreasuryError> {
        require_initialized(&e)?;
        recipient.require_auth();

        let key = DataKey::RecipientBalance(recipient.clone());
        let balance: i128 = e.storage().persistent().get(&key).unwrap_or(0);
        if balance <= 0 {
            return Err(TreasuryError::NoRewardsAvailable);
        }

        bump_instance(&e);
        e.storage().persistent().set(&key, &0i128);
        e.storage().persistent().extend_ttl(
            &key,
            RECIPIENT_BALANCE_BUMP_THRESHOLD,
            RECIPIENT_BALANCE_BUMP_LEDGERS,
        );
        let received_key = DataKey::RecipientReceivedTotal(recipient.clone());
        if e.storage().persistent().has(&received_key) {
            e.storage().persistent().extend_ttl(
                &received_key,
                RECIPIENT_BALANCE_BUMP_THRESHOLD,
                RECIPIENT_BALANCE_BUMP_LEDGERS,
            );
        }

        reward_token(&e)?.transfer(&e.current_contract_address(), &recipient, &balance);
        emit_withdrawn(&e, &recipient, balance);
        Ok(balance)
    }
}
