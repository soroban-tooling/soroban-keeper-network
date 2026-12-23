//! Internal helpers shared by the contract's entry points.
//!
//! Nothing here is part of the published ABI. Mirrors
//! `contracts/keeper-registry/src/internal.rs`.

use soroban_sdk::{token, Address, Env, Vec};

use crate::constants::*;
use crate::errors::TreasuryError;
use crate::types::DataKey;

/// Renews instance-storage TTL. Called from every state-mutating entry point,
/// never from read-only views.
pub(crate) fn bump_instance(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
}

/// Fails with `NotInitialized` unless `initialize` has run. Checked at the
/// top of every mutating entry point that does not already go through
/// `require_admin`, before any persistent storage read or write.
pub(crate) fn require_initialized(e: &Env) -> Result<(), TreasuryError> {
    if e.storage().instance().has(&DataKey::Admin)
        && e.storage().instance().has(&DataKey::RewardToken)
    {
        Ok(())
    } else {
        Err(TreasuryError::NotInitialized)
    }
}

pub(crate) fn require_not_paused(e: &Env) -> Result<(), TreasuryError> {
    if e.storage()
        .instance()
        .get(&DataKey::Paused)
        .unwrap_or(false)
    {
        Err(TreasuryError::ContractPaused)
    } else {
        Ok(())
    }
}

pub(crate) fn require_admin(e: &Env, caller: &Address) -> Result<(), TreasuryError> {
    let admin: Address = e
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(TreasuryError::NotInitialized)?;
    caller.require_auth();
    if *caller != admin {
        return Err(TreasuryError::Unauthorized);
    }
    Ok(())
}

pub(crate) fn recipient_list(e: &Env) -> Vec<Address> {
    e.storage()
        .instance()
        .get(&DataKey::RecipientList)
        .unwrap_or(Vec::new(e))
}

pub(crate) fn recipient_shares(e: &Env, recipient: &Address) -> u32 {
    e.storage()
        .persistent()
        .get(&DataKey::RecipientShares(recipient.clone()))
        .unwrap_or(0u32)
}

/// Writes a recipient's shares and renews the entry's TTL. Every write goes
/// through here so a reweighted recipient's entry can't be left to archive on
/// the TTL it was given at `add_recipient` time.
pub(crate) fn set_recipient_shares(e: &Env, recipient: &Address, shares_bps: u32) {
    let key = DataKey::RecipientShares(recipient.clone());
    e.storage().persistent().set(&key, &shares_bps);
    e.storage().persistent().extend_ttl(
        &key,
        RECIPIENT_BALANCE_BUMP_THRESHOLD,
        RECIPIENT_BALANCE_BUMP_LEDGERS,
    );
}

/// Rejects a single share value outside `1..=MAX_SHARES_BPS`.
pub(crate) fn validate_shares(shares_bps: u32) -> Result<(), TreasuryError> {
    if shares_bps == 0 || shares_bps > MAX_SHARES_BPS {
        return Err(TreasuryError::InvalidShares);
    }
    Ok(())
}

/// Sum of every registered recipient's shares — the pro-rata denominator
/// `distribute` splits against.
pub(crate) fn total_shares(e: &Env, list: &Vec<Address>) -> Result<u32, TreasuryError> {
    let mut total: u32 = 0;
    for recipient in list.iter() {
        total = total
            .checked_add(recipient_shares(e, &recipient))
            .ok_or(TreasuryError::ArithmeticOverflow)?;
    }
    Ok(total)
}

/// Re-validates the whole recipient set after a configuration change: every
/// registered recipient holds a share in `1..=MAX_SHARES_BPS`, and the total
/// stays within `MAX_TOTAL_SHARES`, so the set still defines a valid
/// pro-rata split. An empty set is valid (`distribute` rejects it with
/// `NoRecipients` without moving funds). Called after the change is written;
/// returning an error reverts the whole invocation, so a rejected change
/// leaves storage exactly as it was.
pub(crate) fn validate_recipient_set(e: &Env, list: &Vec<Address>) -> Result<(), TreasuryError> {
    for recipient in list.iter() {
        validate_shares(recipient_shares(e, &recipient))?;
    }
    if total_shares(e, list)? > MAX_TOTAL_SHARES {
        return Err(TreasuryError::InvalidShares);
    }
    Ok(())
}

pub(crate) fn reward_token(e: &Env) -> Result<token::Client<'_>, TreasuryError> {
    let addr: Address = e
        .storage()
        .instance()
        .get(&DataKey::RewardToken)
        .ok_or(TreasuryError::NotInitialized)?;
    Ok(token::Client::new(e, &addr))
}

/// Adds `amount` to a recipient's withdrawable balance and lifetime-received
/// total. Shared by `distribute` (credit) and the source of truth for
/// `withdraw`. Kept as a single helper so the CEI invariant lives in one
/// place, mirroring `keeper-registry::internal::credit_keeper`.
pub(crate) fn credit_recipient(
    e: &Env,
    recipient: &Address,
    amount: i128,
) -> Result<(), TreasuryError> {
    let balance_key = DataKey::RecipientBalance(recipient.clone());
    let current: i128 = e.storage().persistent().get(&balance_key).unwrap_or(0);
    let updated = current
        .checked_add(amount)
        .ok_or(TreasuryError::ArithmeticOverflow)?;
    e.storage().persistent().set(&balance_key, &updated);
    e.storage().persistent().extend_ttl(
        &balance_key,
        RECIPIENT_BALANCE_BUMP_THRESHOLD,
        RECIPIENT_BALANCE_BUMP_LEDGERS,
    );

    let received_key = DataKey::RecipientReceivedTotal(recipient.clone());
    let current_received: i128 = e.storage().persistent().get(&received_key).unwrap_or(0);
    let updated_received = current_received
        .checked_add(amount)
        .ok_or(TreasuryError::ArithmeticOverflow)?;
    e.storage()
        .persistent()
        .set(&received_key, &updated_received);
    e.storage().persistent().extend_ttl(
        &received_key,
        RECIPIENT_BALANCE_BUMP_THRESHOLD,
        RECIPIENT_BALANCE_BUMP_LEDGERS,
    );

    let unwithdrawn = total_unwithdrawn(e)
        .checked_add(amount)
        .ok_or(TreasuryError::ArithmeticOverflow)?;
    e.storage()
        .instance()
        .set(&DataKey::TotalUnwithdrawn, &unwithdrawn);

    Ok(())
}

/// Sum of all currently-unwithdrawn recipient balances.
pub(crate) fn total_unwithdrawn(e: &Env) -> i128 {
    e.storage()
        .instance()
        .get(&DataKey::TotalUnwithdrawn)
        .unwrap_or(0i128)
}

/// Decrements `TotalUnwithdrawn` when a recipient withdraws its balance.
pub(crate) fn decrement_total_unwithdrawn(e: &Env, amount: i128) -> Result<(), TreasuryError> {
    let updated = total_unwithdrawn(e)
        .checked_sub(amount)
        .ok_or(TreasuryError::ArithmeticOverflow)?;
    e.storage()
        .instance()
        .set(&DataKey::TotalUnwithdrawn, &updated);
    Ok(())
}

/// Adds `amount` to the lifetime `TotalDistributed` accumulator.
pub(crate) fn accrue_total_distributed(e: &Env, amount: i128) -> Result<i128, TreasuryError> {
    let current: i128 = e
        .storage()
        .instance()
        .get(&DataKey::TotalDistributed)
        .unwrap_or(0);
    let updated = current
        .checked_add(amount)
        .ok_or(TreasuryError::ArithmeticOverflow)?;
    e.storage()
        .instance()
        .set(&DataKey::TotalDistributed, &updated);
    Ok(updated)
}
