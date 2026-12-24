//! Integration and acceptance tests for `GovernanceClient` (Issue #503).
//!
//! Mirrors the full proposal lifecycle: initialization, view verification,
//! voting power check, proposal creation, voting, evaluation, queuing,
//! timelock delay validation, typed error decoding, execution, and
//! double-execution protection.

use governance::{GovernanceContract, DEFAULT_TIMELOCK_DELAY, DEFAULT_VOTING_PERIOD};
use governance_token::{GovernanceToken, GovernanceTokenClient, ALLOC_EARLY_KEEPERS};
use keeper_registry::{KeeperRegistry, KeeperRegistryClient};
use soroban_keeper_sdk::{
    decode_governance_error, GovernableAction, GovernanceClient, GovernanceError, KeypairSigner,
    ProposalStatus, TransactionSigner, VoteChoice,
};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    Address, Env,
};

#[allow(dead_code)]
struct TestSetup<'a> {
    env: Env,
    admin: Address,
    token_id: Address,
    registry_id: Address,
    governance_id: Address,
    client: GovernanceClient<'a, KeypairSigner>,
    signer: KeypairSigner,
    registry_client: KeeperRegistryClient<'a>,
}

fn setup<'a>(env: &'a Env, signer: &'a KeypairSigner) -> TestSetup<'a> {
    env.mock_all_auths();
    env.ledger().with_mut(|li| {
        li.sequence_number = 1_000;
        li.timestamp = 10_000;
    });

    let admin = signer.address();
    let token_id = env.register(GovernanceToken, ());
    let token_client = GovernanceTokenClient::new(env, &token_id);
    let treasury = Address::generate(env);
    let core_team = Address::generate(env);
    let public_dist = Address::generate(env);
    // Give `admin` the early-keepers allocation (40M KPRS) so it meets both
    // proposal threshold (100k KPRS) and quorum (4M KPRS).
    token_client.initialize(&admin, &admin, &treasury, &core_team, &public_dist);

    let governance_id = env.register(GovernanceContract, ());
    let client = GovernanceClient::new(env, governance_id.clone(), signer);

    let registry_id = env.register(KeeperRegistry, ());
    let registry_client = KeeperRegistryClient::new(env, &registry_id);

    // Wire registry with governance as admin and initial 300 bps fee
    registry_client.initialize(&governance_id, &token_id, &300u32);

    TestSetup {
        env: env.clone(),
        admin,
        token_id,
        registry_id,
        governance_id,
        client,
        signer: KeypairSigner::new(signer.address()),
        registry_client,
    }
}

#[test]
fn test_governance_client_full_proposal_lifecycle_and_views() {
    let env = Env::default();
    let admin_addr = Address::generate(&env);
    let signer = KeypairSigner::new(admin_addr.clone());
    let s = setup(&env, &signer);

    // 1. Initialize governance contract
    s.client
        .initialize(&s.token_id, &s.registry_id)
        .expect("initialization must succeed");

    // Re-initialization must fail and decode GovernanceError::AlreadyInitialized
    let reinit_err = s
        .client
        .initialize(&s.token_id, &s.registry_id)
        .expect_err("re-initialization must fail");
    assert_eq!(
        decode_governance_error(&reinit_err),
        Some(GovernanceError::AlreadyInitialized)
    );

    // 2. Verify all views
    assert_eq!(s.client.version(), 1);
    assert_eq!(s.client.admin().unwrap(), Some(s.admin.clone()));
    assert_eq!(s.client.kprs_token().unwrap(), Some(s.token_id.clone()));
    assert_eq!(s.client.registry().unwrap(), Some(s.registry_id.clone()));

    // 3. Voting power view reflects KPRS token balance
    let voter = Address::generate(&env);
    assert_eq!(s.client.get_voting_power(&voter).unwrap(), 0);
    assert_eq!(
        s.client.get_voting_power(&s.admin).unwrap(),
        ALLOC_EARLY_KEEPERS
    );

    // 4. Create proposal to update voting period (meta-governance action)
    let new_voting_period = 60_000u32;
    let proposal_id = s
        .client
        .create_proposal(&GovernableAction::SetVotingPeriod(new_voting_period))
        .expect("proposal creation must succeed");

    assert_eq!(proposal_id, 1);

    // 5. Query proposal view
    let proposal = s
        .client
        .get_proposal(proposal_id)
        .expect("proposal must exist");
    assert_eq!(proposal.id, proposal_id);
    assert_eq!(proposal.proposer, s.admin);
    assert_eq!(
        proposal.action,
        GovernableAction::SetVotingPeriod(new_voting_period)
    );
    assert_eq!(proposal.status, ProposalStatus::Active);

    // 6. Cast vote
    s.client
        .vote(proposal_id, &VoteChoice::For)
        .expect("casting vote must succeed");

    // 7. Advance past voting period, evaluate, and queue
    env.ledger().with_mut(|li| {
        li.sequence_number += DEFAULT_VOTING_PERIOD + 1;
    });

    let status = s
        .client
        .evaluate_proposal(proposal_id)
        .expect("evaluation must succeed");
    assert_eq!(status, ProposalStatus::Passed);

    let eta = s
        .client
        .queue_proposal(proposal_id)
        .expect("queueing must succeed");

    // 8. Premature execution before timelock ETA must fail with TimelockNotElapsed
    let premature_err = s
        .client
        .execute_proposal(proposal_id)
        .expect_err("premature execution before timelock must fail");
    assert_eq!(
        decode_governance_error(&premature_err),
        Some(GovernanceError::TimelockNotElapsed)
    );

    // 9. Advance ledger sequence past timelock ETA
    env.ledger().with_mut(|li| {
        li.sequence_number = (eta as u32) + DEFAULT_TIMELOCK_DELAY.min(1);
    });

    // 10. Execute proposal
    s.client
        .execute_proposal(proposal_id)
        .expect("execution after timelock must succeed");

    let executed_proposal = s.client.get_proposal(proposal_id).unwrap();
    assert_eq!(executed_proposal.status, ProposalStatus::Executed);

    // 11. Attempting double-execution must fail with ProposalAlreadyExecuted
    let repeat_err = s
        .client
        .execute_proposal(proposal_id)
        .expect_err("double execution must be rejected");
    assert_eq!(
        decode_governance_error(&repeat_err),
        Some(GovernanceError::ProposalAlreadyExecuted)
    );
}

#[test]
fn test_governance_client_nonexistent_proposal_error_decoding() {
    let env = Env::default();
    let admin_addr = Address::generate(&env);
    let signer = KeypairSigner::new(admin_addr.clone());
    let s = setup(&env, &signer);

    s.client
        .initialize(&s.token_id, &s.registry_id)
        .expect("initialization must succeed");

    let err = s
        .client
        .get_proposal(9999)
        .expect_err("nonexistent proposal must error");
    assert_eq!(
        decode_governance_error(&err),
        Some(GovernanceError::ProposalNotFound)
    );
}

#[test]
fn decode_governance_error_covers_all_seventeen_variants() {
    let variants = [
        GovernanceError::AlreadyInitialized,
        GovernanceError::NotInitialized,
        GovernanceError::InsufficientProposerBalance,
        GovernanceError::InvalidParameterValue,
        GovernanceError::ProposalNotFound,
        GovernanceError::VotingEnded,
        GovernanceError::VotingStillActive,
        GovernanceError::AlreadyVoted,
        GovernanceError::QuorumNotMet,
        GovernanceError::PassingThresholdNotMet,
        GovernanceError::TimelockNotElapsed,
        GovernanceError::ProposalAlreadyExecuted,
        GovernanceError::ProposalNotQueued,
        GovernanceError::RegistryCallFailed,
        GovernanceError::Unauthorized,
        GovernanceError::ArithmeticOverflow,
        GovernanceError::InsufficientVotingPower,
    ];
    for variant in variants {
        let err = soroban_keeper_sdk::ClientError::ContractError(format!(
            "{:?}",
            soroban_sdk::Error::from(variant)
        ));
        assert_eq!(
            decode_governance_error(&err),
            Some(variant),
            "variant {variant:?}"
        );
    }

    let unknown = soroban_keeper_sdk::ClientError::ContractError(format!(
        "{:?}",
        soroban_sdk::Error::from_contract_error(18)
    ));
    assert_eq!(decode_governance_error(&unknown), None);
}
