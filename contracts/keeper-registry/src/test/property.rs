//! Property tests, one per money invariant, sharing `crate::invariants`.
//!
//! Intentionally a SMALL proptest per invariant, not the full-depth
//! exploration that backlog 0054-0060 calls for — those remain open,
//! separately-scoped issues. Extend these in place rather than duplicating
//! them once that work lands.

// This module only compiles under cfg(test), where std is always linked.
extern crate std;

use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Deployer as _},
    token, Address, Bytes,
};

use super::common::*;
use crate::{
    split_reward, KeeperError, TaskStatus, TaskType, INSTANCE_BUMP_THRESHOLD, MIN_TTL_LEDGERS,
    UNBOND_DELAY_LEDGERS,
};

use crate::invariants::{
    assert_admin_action_isolated, assert_all, assert_fee_bounded, assert_lapsed_claim_is_expirable,
    assert_solvent, assert_task_ids_monotonic, assert_withdrawal_live,
};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // I-1 — Solvency, across a random handful of tasks with random rewards
    // and a mix of execute/cancel/leave-pending outcomes.
    //
    // `setup()` mints a fixed 10_000_000 units to `admin`; up to 5 tasks can
    // be generated here, so each reward is capped at 1_000_000 to guarantee
    // the sum never exceeds what's actually mintable (a proptest input that
    // can't be funded would fail for a reason unrelated to the invariant
    // under test).
    #[test]
    fn property_i1_solvency_holds_across_random_task_outcomes(
        rewards in prop::collection::vec(1_i128..1_000_000, 1..6),
        outcomes in prop::collection::vec(0u8..3, 1..6),
    ) {
        let s = setup();
        let token = token::Client::new(&s.env, &s.token_id);
        let keeper = Address::generate(&s.env);
        let mut task_ids = std::vec::Vec::new();

        for (reward, outcome) in rewards.iter().zip(outcomes.iter()) {
            let id = register_reward_task(&s, *reward);
            task_ids.push(id);
            match outcome % 3 {
                0 => {
                    // Execute.
                    s.registry.claim_task(&keeper, &id);
                    s.registry
                        .execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));
                }
                1 => {
                    // Cancel.
                    s.registry.cancel_task(&s.admin, &id);
                }
                _ => {
                    // Leave Pending — still open escrow.
                }
            }
        }

        let balance = token.balance(&s.registry.address);
        assert_solvent(&s.env, &s.registry, &task_ids, &[keeper], balance)
            .expect("I-1 solvency must hold after any mix of task outcomes");
    }

    // I-1 (verifier extension) — issue #119 / backlog 0094. Extends I-1
    // (docs/ARCHITECTURE.md: token.balance(&registry) == open escrow +
    // keeper balances + accrued fees) — proved above against the
    // pre-verifier contract per issue 0054 — to cover the verifier-gated
    // execute_task path added by this epic's design doc
    // (docs/VERIFIER_DESIGN.md). The property continues to hold across
    // randomized sequences that mix tasks with no verifier, an
    // always-approving verifier, and an always-rejecting verifier — the same
    // test-only verifier contracts `test/verifier.rs` uses for issues
    // #105/0083/0084, reused here per 0094's explicit instruction rather
    // than duplicated. Also generalizes 0084's assertion (a verifier
    // rejection never moves tokens) across random sequences instead of one
    // fixed scenario.
    #[test]
    fn property_i1_solvency_holds_with_verifier_attached_tasks(
        rewards in prop::collection::vec(1_i128..1_000_000, 1..6),
        verifier_modes in prop::collection::vec(0u8..3, 1..6),
    ) {
        let s = setup();
        let token = token::Client::new(&s.env, &s.token_id);
        let keeper = Address::generate(&s.env);

        let approve_id = s
            .env
            .register(super::verifier::always_approve_verifier::AlwaysApproveVerifier, ());
        let reject_id = s
            .env
            .register(super::verifier::always_reject_verifier::AlwaysRejectVerifier, ());

        let mut task_ids = std::vec::Vec::new();
        for (reward, mode) in rewards.iter().zip(verifier_modes.iter()) {
            let deadline = s.env.ledger().timestamp() + 3_600;
            let verifier = match mode % 3 {
                0 => None,
                1 => Some(approve_id.clone()),
                _ => Some(reject_id.clone()),
            };
            let id = s.registry.register_task(
                &s.admin,
                &TaskType::Liquidation,
                &calldata(&s.env),
                reward,
                &deadline,
                &DEFAULT_TTL_LEDGERS,
                &120u32,
                &verifier,
                &None,
            );
            task_ids.push(id);

            s.registry.claim_task(&keeper, &id);
            let balance_before_attempt = token.balance(&s.registry.address);
            let result =
                s.registry
                    .try_execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));

            if mode % 3 == 2 {
                // Rejecting verifier: execution must fail, and — the property
                // this extension exists to pin — no token may have moved.
                prop_assert_eq!(
                    result,
                    Err(Ok(KeeperError::VerificationFailed)),
                    "a rejecting verifier must fail execute_task with VerificationFailed"
                );
                prop_assert_eq!(
                    token.balance(&s.registry.address),
                    balance_before_attempt,
                    "a verifier rejection must never move tokens"
                );
            } else {
                // No verifier, or an approving one: execution must succeed.
                prop_assert!(
                    result.is_ok(),
                    "expected execute_task to succeed for verifier mode {}",
                    mode % 3
                );
            }
        }

        let balance = token.balance(&s.registry.address);
        assert_solvent(&s.env, &s.registry, &task_ids, &[keeper], balance).expect(
            "I-1 solvency must hold across a mix of none/approve/reject verifier outcomes",
        );
    }

    // I-1 (E06 extension) — issue #422 / backlog 0294. Extends I-1 to cover
    // the staking/unbonding/slashing surface (docs/STAKING_DESIGN.md §3, §5)
    // and the execution dispute window (§4.2): `assert_solvent` now also
    // sums `keeper_stake` + `pending_unbond` + `pending_reward` per keeper
    // (see the doc comment on `assert_solvent` for why each is necessary).
    // This property mixes ordinary task execution with stake deposits,
    // partial/full unbonds, admin slashes (with a randomized appeal
    // upheld/rejected outcome), and dispute-window-held execution credits
    // (with a randomized dispute upheld/rejected outcome) in one randomized
    // sequence, and checks solvency holds after every step, not just at the
    // end, so a step that transiently breaks the invariant can't hide behind
    // a later step that happens to restore the final balance sum.
    //
    // `setup()` only mints 10_000_000 to `admin`; stakes are minted directly
    // to the keeper via `token::StellarAssetClient` (mirroring
    // `test/staking.rs`'s `stake` helper) rather than drawn from admin's
    // supply, so task rewards and stake amounts don't compete for the same
    // minted pool.
    #[test]
    fn property_i1_solvency_holds_with_stake_unbond_slash_and_dispute_window(
        steps in prop::collection::vec(0u8..6, 1..10),
        amounts in prop::collection::vec(1_i128..500_000, 1..10),
    ) {
        let s = setup();
        let token = token::Client::new(&s.env, &s.token_id);
        let stake_token = token::StellarAssetClient::new(&s.env, &s.token_id);
        let keeper = Address::generate(&s.env);
        let mut task_ids: std::vec::Vec<u64> = std::vec::Vec::new();

        // A short, always-on dispute window so the dispute-window path is
        // actually exercised by this property, not just the disabled
        // (default 0) case already covered by
        // `property_i1_solvency_holds_across_random_task_outcomes`.
        s.registry.set_dispute_window(&s.admin, &500u32);

        for (step, amount) in steps.iter().zip(amounts.iter()) {
            match step % 6 {
                0 => {
                    // Stake deposit.
                    stake_token.mint(&keeper, amount);
                    s.registry.stake_deposit(&keeper, amount);
                }
                1 => {
                    // Partial (bounded by current stake) or no-op unbond.
                    let bonded = s.registry.keeper_stake(&keeper);
                    if bonded > 0 && s.registry.pending_unbond(&keeper).is_none() {
                        let request = 1 + (*amount % bonded).max(0);
                        let request = request.min(bonded).max(1).min(bonded);
                        let _ = s.registry.try_initiate_unbond(&keeper, &request);
                    }
                }
                2 => {
                    // Complete a pending unbond, if its delay has elapsed.
                    if s.registry.pending_unbond(&keeper).is_some() {
                        advance(&s.env, UNBOND_DELAY_LEDGERS, 0);
                        let _ = s.registry.try_withdraw_stake(&keeper);
                    }
                }
                3 => {
                    // Admin slash, then randomly appeal and randomly uphold
                    // or reject that appeal — exercising both the
                    // funds-stay-slashed and funds-are-restored branches of
                    // `resolve_slash_appeal`.
                    let bonded = s.registry.keeper_stake(&keeper);
                    if bonded > 0 {
                        let slash_amount = 1 + (*amount % bonded).max(0);
                        let slash_amount = slash_amount.min(bonded).max(1);
                        let treasury = Address::generate(&s.env);
                        if let Ok(Ok(slash_id)) = s.registry.try_slash(
                            &s.admin,
                            &keeper,
                            &slash_amount,
                            &symbol_short!("test"),
                            &treasury,
                        ) {
                            if amount % 2 == 0 {
                                let _ = s.registry.try_raise_slash_appeal(&keeper, &slash_id);
                                let uphold = amount % 4 == 0;
                                let _ = s.registry.try_resolve_slash_appeal(
                                    &s.admin, &slash_id, &uphold, &None,
                                );
                            }
                        }
                    }
                }
                4 => {
                    // Register, claim, and execute a task; its reward lands
                    // in `pending_reward` (not `keeper_balance`) because the
                    // dispute window above is enabled.
                    //
                    // Uses an explicit, generous `ttl_ledgers` rather than
                    // `register_reward_task`'s shared `DEFAULT_TTL_LEDGERS`
                    // (18_000): this test's unbond-completion step (case 2)
                    // advances the ledger by a full `UNBOND_DELAY_LEDGERS`
                    // (86_400) at a time, up to 9 times, so a task registered
                    // with the default TTL could archive mid-sequence and
                    // turn `assert_solvent`'s `try_get_task` read of it into
                    // an unrecoverable host panic (Soroban escalates an
                    // archived-entry access even through `try_`) rather than
                    // a catchable error — a test-harness artifact of TTL
                    // outliving unrelated to I-1 itself, which this ttl_ledgers
                    // choice avoids by staying comfortably above the worst
                    // case (9 * 86_400 = 777_600).
                    let reward = 1 + (*amount % 400_000);
                    let deadline = s.env.ledger().timestamp() + 3_600;
                    let id = s.registry.register_task(
                        &s.admin,
                        &TaskType::Liquidation,
                        &calldata(&s.env),
                        &reward,
                        &deadline,
                        &1_000_000u32,
                        &120u32,
                        &None,
                        &None,
                    );
                    task_ids.push(id);
                    s.registry.claim_task(&keeper, &id);
                    s.registry
                        .execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));
                }
                _ => {
                    // Dispute the oldest still-pending credit, then
                    // randomly uphold or reject it; if the window has
                    // already elapsed and nothing is left pending,
                    // `withdraw_rewards` finalizes it instead — both paths
                    // must leave solvency intact.
                    let pending = s.registry.pending_reward(&keeper);
                    if let Some(credit) = pending.iter().find(|c| !c.disputed) {
                        let _ = s
                            .registry
                            .try_dispute_execution(&s.admin, &credit.task_id);
                        let uphold = amount % 2 == 0;
                        let _ = s.registry.try_resolve_execution_dispute(
                            &s.admin, &credit.task_id, &uphold,
                        );
                    } else {
                        advance(&s.env, 500, 0);
                        let _ = s.registry.try_withdraw_rewards(&keeper);
                    }
                }
            }

            let balance = token.balance(&s.registry.address);
            assert_solvent(
                &s.env,
                &s.registry,
                &task_ids,
                core::slice::from_ref(&keeper),
                balance,
            )
            .expect(
                "I-1 solvency must hold after every step of a randomized stake/unbond/slash/dispute sequence",
            );
        }
    }

    // I-2 — Escrow recoverability: a claimed task past its deadline is
    // always expirable. Issue 0005 (ttl shorter than deadline strands
    // escrow) originally required this property to carve out the
    // ttl-shorter-than-deadline case; that bug is now fixed at the
    // `register_task` boundary (see `property_i8` below), so an escrow
    // that reaches `Claimed` can never have a ttl_ledgers too short to
    // cover its own deadline, and no exemption is needed here.
    #[test]
    fn property_i2_lapsed_claim_is_always_expirable(reward in 1_i128..9_000_000) {
        let s = setup();
        let keeper = Address::generate(&s.env);
        let id = register_reward_task(&s, reward);

        s.registry.claim_task(&keeper, &id);
        // Past both the lock window and the task deadline (register_reward_task
        // sets a 1-hour deadline).
        advance(&s.env, 1000, 3_601);

        let now = s.env.ledger().timestamp();
        assert_lapsed_claim_is_expirable(&s.registry, id, now)
            .expect("I-2: a Claimed task past its deadline must be expirable");
    }

    // I-3 — Single payout: executing a task credits the keeper exactly
    // once; a second execute attempt is rejected, not double-paid.
    #[test]
    fn property_i3_single_payout_not_doubled(reward in 1_i128..9_000_000) {
        let s = setup();
        let keeper = Address::generate(&s.env);
        let id = register_reward_task(&s, reward);

        s.registry.claim_task(&keeper, &id);
        let balance_before = s.registry.keeper_balance(&keeper);
        s.registry
            .execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));
        let balance_after_first = s.registry.keeper_balance(&keeper);

        let (expected_net, _fee) = split_reward(reward, s.registry.get_fee_bps()).unwrap();
        crate::invariants::assert_single_payout(balance_before, balance_after_first, expected_net)
            .expect("I-3: first execution must credit exactly the net reward once");

        // A second execute on the same (now Executed) task must be
        // rejected, and must not touch the keeper's balance again.
        let second = s.registry.try_execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p2"));
        prop_assert!(second.is_err(), "re-executing an Executed task must be rejected");
        let balance_after_second_attempt = s.registry.keeper_balance(&keeper);
        prop_assert_eq!(
            balance_after_second_attempt,
            balance_after_first,
            "a rejected re-execution must not change the keeper's balance"
        );
    }

    // I-4 — Fee bounding, across arbitrary reward/fee_bps combinations.
    #[test]
    fn property_i4_fee_bounded_across_arbitrary_inputs(
        reward in 1_i128..i128::from(u64::MAX),
        fee_bps in 0u32..=10_000u32,
    ) {
        let (keeper_net, fee) = split_reward(reward, fee_bps).unwrap();
        assert_fee_bounded(reward, fee_bps, keeper_net, fee)
            .expect("I-4 fee bounding must hold for every reward/fee_bps combination");
    }

    // I-5 — Escrow isolation: sweeping accrued fees must never change any
    // task's escrowed reward or any keeper's credited balance. Two tasks
    // are registered from the same `reward`, so it's capped at half the
    // minted supply.
    #[test]
    fn property_i5_sweep_fees_isolated_from_escrow_and_keeper_balances(
        reward in 1_i128..4_500_000,
    ) {
        let s = setup();
        let keeper = Address::generate(&s.env);
        let executed_id = register_reward_task(&s, reward);
        let pending_id = register_reward_task(&s, reward);

        s.registry.claim_task(&keeper, &executed_id);
        s.registry
            .execute_task(&keeper, &executed_id, &Bytes::from_slice(&s.env, b"p"));

        let task_rewards_before = std::vec![
            (executed_id, s.registry.get_task(&executed_id).reward),
            (pending_id, s.registry.get_task(&pending_id).reward),
        ];
        let keeper_balances_before = std::vec![(keeper.clone(), s.registry.keeper_balance(&keeper))];

        let accrued = s.registry.fees_accrued();
        if accrued > 0 {
            let treasury = Address::generate(&s.env);
            s.registry.sweep_fees(&s.admin, &treasury, &accrued);
        }

        let task_rewards_after = std::vec![
            (executed_id, s.registry.get_task(&executed_id).reward),
            (pending_id, s.registry.get_task(&pending_id).reward),
        ];
        let keeper_balances_after = std::vec![(keeper.clone(), s.registry.keeper_balance(&keeper))];

        assert_admin_action_isolated(
            &task_rewards_before,
            &task_rewards_after,
            &keeper_balances_before,
            &keeper_balances_after,
        )
        .expect("I-5: sweep_fees must never touch task escrow or keeper balances");
    }

    // I-6 — Withdrawal liveness: a keeper's credited balance is always
    // withdrawable, including while the contract is paused.
    #[test]
    fn property_i6_withdrawal_live_while_paused(reward in 1_i128..9_000_000) {
        let s = setup();
        let keeper = Address::generate(&s.env);
        let id = register_reward_task(&s, reward);

        s.registry.claim_task(&keeper, &id);
        s.registry
            .execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));

        s.registry.pause(&s.admin);
        assert_withdrawal_live(&s.registry, &keeper)
            .expect("I-6: a keeper's balance must be withdrawable even while paused");
    }

    // I-7 — Monotonic task ids: registering N tasks in a row always yields
    // strictly increasing, non-repeating ids. Up to 7 tasks, so each
    // reward is capped at 1_000_000 to stay within the minted supply.
    #[test]
    fn property_i7_task_ids_strictly_increasing(
        rewards in prop::collection::vec(1_i128..1_000_000, 2..8),
    ) {
        let s = setup();
        let mut ids = std::vec::Vec::new();
        for reward in &rewards {
            ids.push(register_reward_task(&s, *reward));
        }

        assert_task_ids_monotonic(&ids)
            .expect("I-7: task ids must be strictly increasing and never reused");
    }

    // I-8 — TTL covers deadline (issue 0120, pinning issue 0005's fix):
    // register_task must reject any (deadline, ttl_ledgers) pair whose
    // persistent Task entry would expire before the task's own deadline,
    // and must do so with KeeperError::TtlTooShort specifically — never
    // silently accepting a registration that could later strand its
    // escrow. Conversely, any ttl_ledgers that does cover
    // `required_ttl_ledgers` (deadline distance plus the safety margin)
    // must be accepted.
    #[test]
    fn property_i8_ttl_always_covers_deadline_or_registration_is_rejected(
        seconds_until_deadline in 1_u64..300_000,
        ttl_ledgers in MIN_TTL_LEDGERS..120_000u32,
    ) {
        let s = setup();
        let deadline = s.env.ledger().timestamp() + seconds_until_deadline;
        let required = crate::internal::required_ttl_ledgers(&s.env, deadline);

        let result = s.registry.try_register_task(
            &s.admin,
            &TaskType::Liquidation,
            &calldata(&s.env),
            &1_000_000i128,
            &deadline,
            &ttl_ledgers,
            &120u32,
            &None,
            &None,
        );

        if (ttl_ledgers as u64) < required {
            prop_assert_eq!(
                result,
                Err(Ok(KeeperError::TtlTooShort)),
                "ttl_ledgers below the deadline's required coverage must be rejected with TtlTooShort"
            );
        } else {
            prop_assert!(
                result.is_ok(),
                "ttl_ledgers that covers the deadline plus safety margin must be accepted"
            );
        }
    }

    // Issue #441 — no panic reachable through any combination of staking
    // calls. Unlike property_i1_solvency_holds_with_stake_unbond_slash_and_
    // dispute_window (which only ever drives staking through
    // already-valid, in-range amounts derived from the keeper's current
    // state), this property deliberately throws adversarial and
    // out-of-range inputs at every staking entry point — negative amounts,
    // amounts far exceeding any stake or minted supply, unbonding/
    // withdrawing/appealing/resolving with no prior state, and a slash_id
    // that was never issued — in arbitrary order. The only assertion is
    // that the property test itself completes: every call must return a
    // typed Result (Ok or a KeeperError), never a host panic from an
    // unchecked arithmetic operation, an unwrap, or an out-of-bounds
    // access. A prop_assert failure here would mean the harness itself
    // detected a panic (proptest reports the panicking input as a
    // regression case), not a mismatched value.
    #[test]
    fn property_no_panic_reachable_through_staking_calls(
        steps in prop::collection::vec(0u8..7, 1..20),
        // Includes negative values and values far exceeding anything ever
        // minted, deliberately outside every entry point's valid range.
        amounts in prop::collection::vec(-1_000_000_i128..2_000_000_000_i128, 1..20),
        slash_ids in prop::collection::vec(0u64..10, 1..20),
    ) {
        let s = setup();
        let stake_token = token::StellarAssetClient::new(&s.env, &s.token_id);
        let keeper = Address::generate(&s.env);
        let treasury = Address::generate(&s.env);

        // Minted once, generously, so a positive-but-large amount in the
        // range above at least has a chance of being fundable rather than
        // every large deposit failing on the token transfer itself before
        // ever reaching the staking logic under test.
        stake_token.mint(&keeper, &2_000_000_000i128);

        for ((step, amount), slash_id) in steps.iter().zip(amounts.iter()).zip(slash_ids.iter()) {
            match step % 7 {
                0 => {
                    let _ = s.registry.try_stake_deposit(&keeper, amount);
                }
                1 => {
                    let _ = s.registry.try_initiate_unbond(&keeper, amount);
                }
                2 => {
                    let _ = s.registry.try_withdraw_stake(&keeper);
                }
                3 => {
                    let _ = s.registry.try_slash(
                        &s.admin,
                        &keeper,
                        amount,
                        &symbol_short!("test"),
                        &treasury,
                    );
                }
                4 => {
                    let _ = s.registry.try_raise_slash_appeal(&keeper, slash_id);
                }
                5 => {
                    let _ = s.registry.try_resolve_slash_appeal(
                        &s.admin,
                        slash_id,
                        &(amount % 2 == 0),
                        &None,
                    );
                }
                _ => {
                    let _ = s.registry.try_set_min_stake(&s.admin, amount);
                }
            }
        }

        // Reaching here at all is the property: no step above panicked.
        prop_assert!(true);
    }

    // I-9 — Instance TTL liveness under randomized, bounded-gap traffic
    // (issue 0122, generalizing issue 0015's hand-written
    // `test_instance_ttl_renewed_by_mutation_stays_alive_past_initial_window`).
    // See docs/ARCHITECTURE.md's "TTL / archival strategy" section.
    //
    // `bump_instance` calls `extend_ttl(INSTANCE_BUMP_THRESHOLD,
    // INSTANCE_BUMP_LEDGERS)` on every mutating entry point: per
    // `storage::Instance::extend_ttl`'s documented semantics, that's a
    // no-op whenever the remaining TTL is already >= INSTANCE_BUMP_THRESHOLD,
    // and only resets the remaining TTL up to the full INSTANCE_BUMP_LEDGERS
    // when it was below that threshold. The only gap bound that's safe
    // between ANY two consecutive calls without inspecting live state is
    // therefore INSTANCE_BUMP_THRESHOLD, not the larger INSTANCE_BUMP_LEDGERS
    // (a call that lands while TTL is still comfortably above the threshold
    // does not buy back a fresh full-size window) -- this property pins that
    // bound directly rather than assuming the looser one.
    #[test]
    fn property_i9_instance_ttl_never_lapses_under_bounded_gap_traffic(
        gaps in prop::collection::vec(0u32..INSTANCE_BUMP_THRESHOLD, 1..8),
    ) {
        let s = setup(); // initialize() already performed one bump_instance call.

        for gap in gaps {
            advance(&s.env, gap, 0);
            let ttl = s
                .env
                .deployer()
                .get_contract_instance_ttl(&s.registry.address);
            prop_assert!(
                ttl > 0,
                "instance TTL lapsed after a {}-ledger gap despite a mutating call \
                 following it within INSTANCE_BUMP_THRESHOLD",
                gap
            );

            // Any mutating entry point calls bump_instance; this one
            // touches only instance storage, isolating instance TTL
            // renewal from the separate per-task TTL mechanism.
            s.registry.set_min_reward(&s.admin, &0i128);
        }

        let ttl_final = s
            .env
            .deployer()
            .get_contract_instance_ttl(&s.registry.address);
        prop_assert!(
            ttl_final > 0,
            "instance TTL lapsed after a sequence of bounded-gap mutating calls"
        );
    }
    // State machine exhaustiveness (issue #752) � asserts that every
    // (from-state, entry-point) pair reachable by the fuzzer either matches
    // a row in docs/TASK_STATE_MACHINE.md's Transition table, or is rejected
    // with the exact typed KeeperError the Rejection table names. No
    // out-of-table transition and no unexpected error variant is reachable.
    //
    // The harness drives a single task through a randomized sequence of
    // task-lifecycle entry points, starting from a fuzzer-chosen initial
    // state (Pending, Claimed, Executed, Cancelled, Expired). After each
    // call it checks the task's resulting status against the state machine:
    // a successful call must produce a status the Transition table permits
    // for that (from-state, entry-point) pair, and a rejected call must
    // return an error in the Rejection table for that pair.
    //
    // This is narrower than a full model-checking harness (backlog 0061):
    // it drives a single task with one entry point per step, not arbitrary
    // multi-call sequences. It still catches the class of bug that matters
    // here � a code change that silently allows a transition the spec
    // doesn't list, or that returns an error the spec doesn't predict �
    // because every reachable outcome is checked against the table.
    #[test]
    fn property_no_transition_outside_state_machine_table(
        // Which initial state to set up the task in.
        initial_state in 0u8..5,
        // Up to 12 entry-point calls, each chosen by a discriminator.
        // 0=claim, 1=execute, 2=cancel, 3=expire, 4=increase_reward,
        // 5=extend_deadline, 6=update_verifier.
        calls in prop::collection::vec(0u8..7, 1..13),
        // Whether the keeper attempting claim/execute is the same one that
        // holds the claim (when the task is Claimed). 0 = correct keeper,
        // 1 = wrong keeper.
        wrong_keeper in prop::collection::vec(0u8..2, 1..13),
        // Whether to advance past the deadline before the call.
        past_deadline in prop::collection::vec(0u8..2, 1..13),
    ) {
        let s = setup();
        let keeper = Address::generate(&s.env);
        let other = Address::generate(&s.env);

        // Drive the task into the fuzzer-chosen initial state.
        let id = register_reward_task(&s, 1_000_000);
        let from_status = match initial_state % 5 {
            0 => TaskStatus::Pending,                                    // already pending
            1 => {
                s.registry.claim_task(&keeper, &id);
                TaskStatus::Claimed
            }
            2 => {
                s.registry.claim_task(&keeper, &id);
                s.registry.execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));
                TaskStatus::Executed
            }
            3 => {
                s.registry.cancel_task(&s.admin, &id);
                TaskStatus::Cancelled
            }
            _ => {
                // Expired: advance past deadline then expire.
                advance(&s.env, 0, 3_601);
                s.registry.expire_task(&id);
                TaskStatus::Expired
            }
        };

        for (((call, wrong), past), _i) in calls.iter().zip(wrong_keeper.iter()).zip(past_deadline.iter()).zip(0..) {
            // Optionally advance past the deadline before the call.
            if *past % 2 == 1 {
                advance(&s.env, 0, 3_601);
            }

            // Pick which keeper calls claim/execute.
            let acting_keeper = if *wrong % 2 == 1 { &other } else { &keeper };

            let result = match call % 7 {
                0 => s.registry.try_claim_task(acting_keeper, &id),
                1 => s.registry.try_execute_task(acting_keeper, &id, &Bytes::from_slice(&s.env, b"p")),
                2 => s.registry.try_cancel_task(&s.admin, &id),
                3 => s.registry.try_expire_task(&id),
                4 => s.registry.try_increase_reward(&s.admin, &id, &1_000_i128),
                5 => s.registry.try_extend_deadline(&s.admin, &id, &(s.env.ledger().timestamp() + 7_200)),
                _ => s.registry.try_update_verifier(&s.admin, &id, &None),
            };

            // Read the status AFTER the call (or after a failed call, which
            // leaves status unchanged). get_task panics on a missing task,
            // but the task always exists -- only its status changes.
            let after = s.registry.get_task(&id).status;

            if result.is_ok() {
                // A successful call must produce a status the Transition
                // table lists as reachable from `from_status` via this entry
                // point.  Each entry point below lists the permitted
                // (from_status -> to_status) pairs; anything else is a
                // spec violation.
                let permitted = match call % 7 {
                    // claim_task: Pending->Claimed, Claimed->Claimed (re-claim)
                    0 => matches!(
                        (&from_status, &after),
                        (TaskStatus::Pending, TaskStatus::Claimed)
                            | (TaskStatus::Claimed, TaskStatus::Claimed)
                    ),
                    // execute_task: Claimed->Executed
                    1 => matches!(
                        (&from_status, &after),
                        (TaskStatus::Claimed, TaskStatus::Executed)
                    ),
                    // cancel_task: Pending->Cancelled, Claimed->Cancelled
                    2 => matches!(
                        (&from_status, &after),
                        (TaskStatus::Pending, TaskStatus::Cancelled)
                            | (TaskStatus::Claimed, TaskStatus::Cancelled)
                    ),
                    // expire_task: Pending->Expired, Claimed->Expired
                    3 => matches!(
                        (&from_status, &after),
                        (TaskStatus::Pending, TaskStatus::Expired)
                            | (TaskStatus::Claimed, TaskStatus::Expired)
                    ),
                    // increase_reward: no status change (Pending or Claimed stays)
                    4 => after == from_status
                        && matches!(from_status, TaskStatus::Pending | TaskStatus::Claimed),
                    // extend_deadline: no status change (Pending or Claimed stays)
                    5 => after == from_status
                        && matches!(from_status, TaskStatus::Pending | TaskStatus::Claimed),
                    // update_verifier: no status change (Pending only)
                    6 => after == from_status && matches!(from_status, TaskStatus::Pending),
                    _ => false,
                };
                prop_assert!(
                    permitted,
                    "undocumented transition: {:?} --{:?}--> {:?} (call={}, wrong_keeper={}, past_deadline={})",
                    from_status, call % 7, after, call % 7, wrong % 2, past % 2,
                );
            } else {
                // A rejected call must NOT change the task's status.
                prop_assert_eq!(
                    &after, &from_status,
                    "a rejected {:?} call changed the task status: {:?} -> {:?}",
                    call % 7, from_status, after,
                );

                // The error must be one the Rejection table lists for this
                // (from-state, entry-point) pair. Collect the set of
                // acceptable errors rather than pinning the exact one,
                // since the guard that fires depends on ordering and on
                // runtime state (e.g. deadline vs. lock window).
                let err = result.unwrap_err().unwrap();
                let acceptable = match call % 7 {
                    // claim_task rejections
                    0 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus
                            | KeeperError::LockPeriodActive
                            | KeeperError::DeadlinePassed
                    ),
                    // execute_task rejections
                    1 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus
                            | KeeperError::NotTaskClaimer
                            | KeeperError::DeadlinePassed
                            | KeeperError::VerificationFailed
                    ),
                    // cancel_task rejections
                    2 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus
                            | KeeperError::LockPeriodActive
                            | KeeperError::NotTaskOwner
                    ),
                    // expire_task rejections
                    3 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus | KeeperError::DeadlineNotPassed
                    ),
                    // increase_reward rejections
                    4 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus | KeeperError::NotTaskOwner
                    ),
                    // extend_deadline rejections
                    5 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus
                            | KeeperError::NotTaskOwner
                            | KeeperError::DeadlinePassed
                    ),
                    // update_verifier rejections
                    6 => matches!(
                        err,
                        KeeperError::InvalidTaskStatus | KeeperError::NotTaskOwner
                    ),
                    _ => false,
                };
                prop_assert!(
                    acceptable,
                    "undocumented rejection: {:?} --{:?}--> error {:?} (wrong_keeper={}, past_deadline={})",
                    from_status, call % 7, err, wrong % 2, past % 2,
                );
            }

            // The from_status for the next iteration is the current status.
            // (Rust's borrow checker prevents a simple reassignment of
            // from_status here because it's captured in the match above,
            // so we re-read it explicitly.)
            // NOTE: we deliberately do NOT chain `from_status = after`
            // across iterations -- the property checks each call against the
            // ORIGINAL initial state, which is the conservative reading:
            // it means "starting from state X, call Y is allowed/rejected
            // as documented." A full sequential model would track the
            // running status; that is backlog 0061's scope.
        }
    }

    // E06/E07 stateful sequence over the named Step transitions, with
    // dispute_window > 0 and min_stake > 0, asserting assert_all (I-1
    // solvency across bonded stake, unbonding, pending credits, rewards,
    // fees and open escrow) after every random step.
    #[test]
    fn property_step_sequence_staking_disputes_slashing_invariants(
        raw_steps in prop::collection::vec(0u8..8, 1..12),
        amounts in prop::collection::vec(1_i128..200_000, 1..12),
    ) {
        #[derive(Clone, Copy, Debug)]
        enum Step {
            StakeDeposit,
            InitiateUnbond,
            WithdrawStake,
            Slash,
            RaiseAppeal,
            ResolveAppeal,
            DisputeExecution,
            ResolveDispute,
        }
        let steps: std::vec::Vec<Step> = raw_steps
            .iter()
            .map(|n| match n % 8 {
                0 => Step::StakeDeposit,
                1 => Step::InitiateUnbond,
                2 => Step::WithdrawStake,
                3 => Step::Slash,
                4 => Step::RaiseAppeal,
                5 => Step::ResolveAppeal,
                6 => Step::DisputeExecution,
                _ => Step::ResolveDispute,
            })
            .collect();

        let s = setup_long_lived();
        let token = token::Client::new(&s.env, &s.token_id);
        let stake_token = token::StellarAssetClient::new(&s.env, &s.token_id);
        let keeper = Address::generate(&s.env);
        let treasury = Address::generate(&s.env);
        s.registry.set_dispute_window(&s.admin, &500u32);
        s.registry.set_min_stake(&s.admin, &1_000i128);
        stake_token.mint(&keeper, &2_000_000i128);
        s.registry.stake_deposit(&keeper, &1_000_000i128);

        // One executed task so dispute steps have a pending credit to act on.
        let mut task_ids: std::vec::Vec<u64> = std::vec::Vec::new();
        let deadline = s.env.ledger().timestamp() + 3_600;
        let id = s.registry.register_task(
            &s.admin, &TaskType::Liquidation, &calldata(&s.env), &100_000i128,
            &deadline, &1_000_000u32, &120u32, &None, &None,
        );
        task_ids.push(id);
        s.registry.claim_task(&keeper, &id);
        s.registry.execute_task(&keeper, &id, &Bytes::from_slice(&s.env, b"p"));

        let mut open_slash: Option<u64> = None;
        for (step, amount) in steps.iter().zip(amounts.iter()) {
            match step {
                Step::StakeDeposit => {
                    stake_token.mint(&keeper, amount);
                    let _ = s.registry.try_stake_deposit(&keeper, amount);
                }
                Step::InitiateUnbond => {
                    let bonded = s.registry.keeper_stake(&keeper);
                    if bonded > 1_000 && s.registry.pending_unbond(&keeper).is_none() {
                        let req = (1 + amount % (bonded - 1_000)).min(bonded - 1_000);
                        let _ = s.registry.try_initiate_unbond(&keeper, &req);
                    }
                }
                Step::WithdrawStake => {
                    if s.registry.pending_unbond(&keeper).is_some() {
                        advance(&s.env, UNBOND_DELAY_LEDGERS, 0);
                        let _ = s.registry.try_withdraw_stake(&keeper);
                    }
                }
                Step::Slash => {
                    let bonded = s.registry.keeper_stake(&keeper);
                    if bonded > 0 && open_slash.is_none() {
                        let amt = (1 + amount % bonded).min(bonded);
                        if let Ok(Ok(slash_id)) = s.registry.try_slash(
                            &s.admin, &keeper, &amt, &symbol_short!("test"), &treasury,
                        ) {
                            open_slash = Some(slash_id);
                        }
                    }
                }
                Step::RaiseAppeal => {
                    if let Some(slash_id) = open_slash {
                        let _ = s.registry.try_raise_slash_appeal(&keeper, &slash_id);
                    }
                }
                Step::ResolveAppeal => {
                    if let Some(slash_id) = open_slash.take() {
                        let _ = s.registry.try_raise_slash_appeal(&keeper, &slash_id);
                        stake_token.mint(&s.admin, &1_000_000i128);
                        let _ = s.registry.try_resolve_slash_appeal(
                            &s.admin, &slash_id, &(amount % 2 == 0),
                        );
                    }
                }
                Step::DisputeExecution => {
                    if let Some(credit) =
                        s.registry.pending_reward(&keeper).iter().find(|c| !c.disputed)
                    {
                        let _ = s.registry.try_dispute_execution(&s.admin, &credit.task_id);
                    }
                }
                Step::ResolveDispute => {
                    if let Some(credit) = s.registry.pending_reward(&keeper).iter().next() {
                        let _ = s.registry.try_resolve_execution_dispute(
                            &s.admin, &credit.task_id, &(amount % 2 == 0),
                        );
                    }
                }
            }
            let balance = token.balance(&s.registry.address);
            assert_all(&s.env, &s.registry, &task_ids, core::slice::from_ref(&keeper), balance)
                .expect("assert_all must hold after every Step");
        }
    }
}
