//! TTL renewal consistency across treasury mutation paths.

use soroban_sdk::testutils::{storage::Persistent as _, Address as _, Deployer as _, Ledger as _};
use soroban_sdk::Address;

use super::common::*;
use crate::{DataKey, INSTANCE_BUMP_LEDGERS, RECIPIENT_BALANCE_BUMP_LEDGERS};

fn advance(env: &soroban_sdk::Env, ledgers: u32) {
    env.ledger().with_mut(|li| li.sequence_number += ledgers);
}

fn persistent_ttl(s: &TestSetup, key: &DataKey) -> u32 {
    s.env.as_contract(&s.treasury.address, || {
        s.env.storage().persistent().get_ttl(key)
    })
}

#[test]
fn test_distribute_and_withdraw_renew_recipient_entry_ttls() {
    let s = setup();
    let r = Address::generate(&s.env);
    s.treasury.add_recipient(&s.admin, &r, &1_000u32);
    s.treasury.distribute(&s.admin, &1_000i128);

    advance(&s.env, 60_000);
    let balance_key = DataKey::RecipientBalance(r.clone());
    let received_key = DataKey::RecipientReceivedTotal(r.clone());
    let shares_key = DataKey::RecipientShares(r.clone());
    let (b0, t0) = (
        persistent_ttl(&s, &balance_key),
        persistent_ttl(&s, &received_key),
    );

    // Active traffic renews instance + credited recipient entries.
    s.treasury.distribute(&s.admin, &1_000i128);
    assert!(persistent_ttl(&s, &balance_key) > b0);
    assert!(persistent_ttl(&s, &received_key) > t0);
    assert!(
        s.env
            .deployer()
            .get_contract_instance_ttl(&s.treasury.address)
            > INSTANCE_BUMP_LEDGERS - 1_000
    );

    // Admin reconfiguration renews the shares entry too.
    let sh0 = persistent_ttl(&s, &shares_key);
    s.treasury.update_recipient_shares(&s.admin, &r, &2_000u32);
    assert!(persistent_ttl(&s, &shares_key) > sh0);

    advance(&s.env, 60_000);
    let b1 = persistent_ttl(&s, &balance_key);
    assert_eq!(s.treasury.withdraw(&r), 2_000i128);
    assert!(persistent_ttl(&s, &balance_key) > b1);
    assert!(persistent_ttl(&s, &received_key) > RECIPIENT_BALANCE_BUMP_LEDGERS - 1_000);

    assert_eq!(s.treasury.recipient_total_received(&r), 2_000i128);
    let _ = shares_key;
}

#[test]
fn test_views_never_renew_ttl() {
    let s = setup();
    let r = Address::generate(&s.env);
    s.treasury.add_recipient(&s.admin, &r, &1_000u32);
    s.treasury.distribute(&s.admin, &1_000i128);
    advance(&s.env, 60_000);

    let instance_before = s
        .env
        .deployer()
        .get_contract_instance_ttl(&s.treasury.address);
    let balance_key = DataKey::RecipientBalance(r.clone());
    let balance_before = persistent_ttl(&s, &balance_key);

    let _ = s.treasury.admin();
    let _ = s.treasury.is_paused();
    let _ = s.treasury.recipients();
    let _ = s.treasury.recipient_balance(&r);
    let _ = s.treasury.recipient_total_received(&r);
    let _ = s.treasury.total_distributed();

    assert_eq!(
        s.env
            .deployer()
            .get_contract_instance_ttl(&s.treasury.address),
        instance_before
    );
    assert_eq!(persistent_ttl(&s, &balance_key), balance_before);
}
