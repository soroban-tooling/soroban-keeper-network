#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, vec, Address, BytesN, Env, IntoVal,
    Symbol, Val,
};

pub mod events;
pub use events::*;

pub const VERSION: u32 = 1;
pub const ONE_TOKEN: i128 = 10_000_000; // 10^7 stroops (7 decimals)
pub const DEFAULT_PROPOSAL_THRESHOLD: i128 = 100_000 * ONE_TOKEN; // 100,000 KPRS
pub const DEFAULT_VOTING_PERIOD: u32 = 50_400; // ~7 days in ledgers (at ~5s per ledger)
pub const DEFAULT_TIMELOCK_DELAY: u32 = 28_800; // 48 hours in ledgers (PRD §6.2, §11)
pub const DEFAULT_QUORUM_BPS: u32 = 400; // 4% of total supply (400 bps)

pub const INSTANCE_BUMP_THRESHOLD: u32 = 100_000;
pub const INSTANCE_BUMP_LEDGERS: u32 = 300_000;
pub const PERSISTENT_BUMP_THRESHOLD: u32 = 100_000;
pub const PERSISTENT_BUMP_LEDGERS: u32 = 300_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum GovernanceError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InsufficientProposerBalance = 3,
    InvalidParameterValue = 4,
    ProposalNotFound = 5,
    VotingEnded = 6,
    VotingStillActive = 7,
    AlreadyVoted = 8,
    QuorumNotMet = 9,
    PassingThresholdNotMet = 10,
    TimelockNotElapsed = 11,
    ProposalAlreadyExecuted = 12,
    ProposalNotQueued = 13,
    RegistryCallFailed = 14,
    Unauthorized = 15,
    ArithmeticOverflow = 16,
    InsufficientVotingPower = 17,
    ProposalNotCancellable = 18,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum VoteChoice {
    Against = 0,
    For = 1,
    Abstain = 2,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VoteRecord {
    pub choice: VoteChoice,
    pub weight: i128,
}

/// Closed enumeration of governable actions supported by the network (PRD / Issue #488 & #491).
/// Arbitrary contract calls are explicitly rejected.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GovernableAction {
    // ── Registry Parameters ──
    SetFeeBps(u32),
    SetMinReward(i128),
    SetReputationFloor(u32),
    PauseRegistry,
    UnpauseRegistry,

    // ── Registry Staking, Disputes & Fees (E06) ──
    Slash(Address, i128, Symbol, Address),
    ResolveSlashAppeal(u64, bool),
    ResolveExecutionDispute(u64, bool),
    SetMinStake(i128),
    SetDisputeWindow(u32),
    SweepFees(Address, i128),

    // ── Treasury Parameters ──
    AddTreasuryRecipient(Address, u32),
    RemoveTreasuryRecipient(Address),
    UpdateTreasuryShares(Address, u32),
    PauseTreasury,
    UnpauseTreasury,

    // ── Meta-Governance (Governance Contract itself) ──
    SetVotingPeriod(u32),
    SetTimelockDelay(u32),
    SetQuorumBps(u32),
    SetProposalThreshold(i128),

    // ── Contract Upgrades ──
    UpgradeRegistry(BytesN<32>),
    UpgradeTreasury(BytesN<32>),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProposalStatus {
    Active,
    Passed,
    Queued,
    Executed,
    Defeated,
    Cancelled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub id: u64,
    pub proposer: Address,
    pub action: GovernableAction,
    pub status: ProposalStatus,
    pub created_at: u64,
    pub voting_end: u64,
    pub eta: u64,
    pub votes_for: i128,
    pub votes_against: i128,
    pub votes_abstain: i128,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Initialized,
    KprsToken,
    Registry,
    Treasury,
    ProposalThreshold,
    VotingPeriod,
    TimelockDelay,
    QuorumBps,
    ProposalCount,
    TotalSupply,
    Proposal(u64),
    Vote(u64, Address),
    VoterPower(u64, Address),
}

#[contract]
pub struct GovernanceContract;

#[contractimpl]
impl GovernanceContract {
    /// Initialize the governance contract with its dependencies and default parameters.
    pub fn initialize(
        env: Env,
        admin: Address,
        kprs_token: Address,
        registry: Address,
    ) -> Result<(), GovernanceError> {
        if env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::AlreadyInitialized);
        }

        admin.require_auth();

        if kprs_token == registry {
            return Err(GovernanceError::InvalidParameterValue);
        }

        let total_supply = match env.try_invoke_contract::<i128, soroban_sdk::Error>(
            &kprs_token,
            &Symbol::new(&env, "total_supply"),
            soroban_sdk::Vec::<Val>::new(&env),
        ) {
            Ok(Ok(supply)) if supply > 0 => supply,
            _ => return Err(GovernanceError::InvalidParameterValue),
        };

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::KprsToken, &kprs_token);
        env.storage().instance().set(&DataKey::Registry, &registry);
        env.storage()
            .instance()
            .set(&DataKey::ProposalThreshold, &DEFAULT_PROPOSAL_THRESHOLD);
        env.storage()
            .instance()
            .set(&DataKey::VotingPeriod, &DEFAULT_VOTING_PERIOD);
        env.storage()
            .instance()
            .set(&DataKey::TimelockDelay, &DEFAULT_TIMELOCK_DELAY);
        env.storage()
            .instance()
            .set(&DataKey::QuorumBps, &DEFAULT_QUORUM_BPS);
        env.storage().instance().set(&DataKey::ProposalCount, &0u64);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &total_supply);
        env.storage().instance().set(&DataKey::Initialized, &true);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);

        env.events().publish(
            (Symbol::new(&env, "governance_initialized"), admin),
            (kprs_token, registry),
        );

        Ok(())
    }

    /// Creates a proposal against the closed list of governable parameters.
    ///
    /// Requires authorization from `proposer` and verifies the proposer holds at least
    /// the minimum holding threshold (`ProposalThreshold`).
    pub fn create_proposal(
        env: Env,
        proposer: Address,
        action: GovernableAction,
    ) -> Result<u64, GovernanceError> {
        proposer.require_auth();

        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }

        // Enforce the minimum-holding threshold
        let balance = Self::internal_get_voting_power(&env, &proposer)?;
        let threshold: i128 = env
            .storage()
            .instance()
            .get(&DataKey::ProposalThreshold)
            .unwrap_or(DEFAULT_PROPOSAL_THRESHOLD);

        if balance < threshold {
            return Err(GovernanceError::InsufficientProposerBalance);
        }

        // Validate the action within defined safe parameter bounds
        Self::internal_validate_action(&action)?;

        let count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0);
        let proposal_id = count
            .checked_add(1)
            .ok_or(GovernanceError::ArithmeticOverflow)?;

        let current_ledger = env.ledger().sequence();
        let voting_period: u32 = env
            .storage()
            .instance()
            .get(&DataKey::VotingPeriod)
            .unwrap_or(DEFAULT_VOTING_PERIOD);
        let voting_end = current_ledger.saturating_add(voting_period);

        let proposal = Proposal {
            id: proposal_id,
            proposer: proposer.clone(),
            action: action.clone(),
            status: ProposalStatus::Active,
            created_at: current_ledger as u64,
            voting_end: voting_end as u64,
            eta: 0,
            votes_for: 0,
            votes_against: 0,
            votes_abstain: 0,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage()
            .instance()
            .set(&DataKey::ProposalCount, &proposal_id);

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
        env.storage().persistent().extend_ttl(
            &DataKey::Proposal(proposal_id),
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );

        env.events().publish(
            (Symbol::new(&env, "proposal_created"), proposal_id, proposer),
            voting_end,
        );

        Ok(proposal_id)
    }

    /// Cast a vote on an active proposal.
    ///
    /// The voter's voting power is determined by their checkpointed KPRS balance
    /// at the proposal creation ledger (`proposal.created_at`). This snapshotting
    /// mechanism guarantees that subsequent token transfers, flash loans, or acquisitions
    /// during the voting period do not alter voting weight for this proposal.
    pub fn vote(
        env: Env,
        voter: Address,
        proposal_id: u64,
        choice: VoteChoice,
    ) -> Result<(), GovernanceError> {
        voter.require_auth();

        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Active {
            return Err(GovernanceError::VotingEnded);
        }

        let current_ledger = env.ledger().sequence();
        if (current_ledger as u64) > proposal.voting_end {
            return Err(GovernanceError::VotingEnded);
        }

        let vote_key = DataKey::Vote(proposal_id, voter.clone());
        if env.storage().persistent().has(&vote_key) {
            return Err(GovernanceError::AlreadyVoted);
        }

        let weight = Self::internal_get_voting_power_at(&env, &voter, proposal.created_at as u32)?;
        if weight <= 0 {
            return Err(GovernanceError::InsufficientVotingPower);
        }

        match choice {
            VoteChoice::For => {
                proposal.votes_for = proposal
                    .votes_for
                    .checked_add(weight)
                    .ok_or(GovernanceError::ArithmeticOverflow)?;
            }
            VoteChoice::Against => {
                proposal.votes_against = proposal
                    .votes_against
                    .checked_add(weight)
                    .ok_or(GovernanceError::ArithmeticOverflow)?;
            }
            VoteChoice::Abstain => {
                proposal.votes_abstain = proposal
                    .votes_abstain
                    .checked_add(weight)
                    .ok_or(GovernanceError::ArithmeticOverflow)?;
            }
        }

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage()
            .persistent()
            .set(&vote_key, &VoteRecord { choice, weight });

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
        env.storage().persistent().extend_ttl(
            &DataKey::Proposal(proposal_id),
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );
        env.storage().persistent().extend_ttl(
            &vote_key,
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );

        env.events().publish(
            (Symbol::new(&env, "vote_cast"), proposal_id, voter),
            (choice as u32, weight),
        );

        Ok(())
    }

    /// Returns the current vote tallies `(votes_for, votes_against, votes_abstain)` for a proposal.
    pub fn get_tallies(env: Env, proposal_id: u64) -> Result<(i128, i128, i128), GovernanceError> {
        let proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;
        Ok((
            proposal.votes_for,
            proposal.votes_against,
            proposal.votes_abstain,
        ))
    }

    /// Returns whether `voter` has voted on `proposal_id`.
    pub fn has_voted(env: Env, proposal_id: u64, voter: Address) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::Vote(proposal_id, voter))
    }

    /// Returns the vote record of `voter` on `proposal_id`, if cast.
    pub fn get_vote(env: Env, proposal_id: u64, voter: Address) -> Option<VoteRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::Vote(proposal_id, voter))
    }

    /// Read an account's historical KPRS token balance at a specific ledger sequence.
    pub fn get_voting_power_at(
        env: Env,
        account: Address,
        ledger: u32,
    ) -> Result<i128, GovernanceError> {
        Self::internal_get_voting_power_at(&env, &account, ledger)
    }

    /// Evaluates an open proposal once its voting period has ended.
    ///
    /// Transitions proposal status deterministically:
    /// - Fails with `ProposalStatus::Defeated` if quorum is not met (`total_votes < quorum_threshold`).
    /// - Fails with `ProposalStatus::Defeated` if quorum is met but passing threshold is not (`votes_for <= votes_against`).
    /// - Passes with `ProposalStatus::Passed` if quorum is met AND `votes_for > votes_against`.
    pub fn evaluate_proposal(
        env: Env,
        proposal_id: u64,
    ) -> Result<ProposalStatus, GovernanceError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Active {
            return Ok(proposal.status);
        }

        let current_ledger = env.ledger().sequence() as u64;
        if current_ledger <= proposal.voting_end {
            return Err(GovernanceError::VotingStillActive);
        }

        let total_votes = proposal
            .votes_for
            .checked_add(proposal.votes_against)
            .and_then(|sum| sum.checked_add(proposal.votes_abstain))
            .ok_or(GovernanceError::ArithmeticOverflow)?;
        let quorum = Self::quorum_threshold(env.clone());

        if total_votes < quorum {
            proposal.status = ProposalStatus::Defeated;
            env.events().publish(
                (Symbol::new(&env, "proposal_defeated"), proposal_id),
                (total_votes, quorum),
            );
        } else if proposal.votes_for <= proposal.votes_against {
            proposal.status = ProposalStatus::Defeated;
            env.events().publish(
                (Symbol::new(&env, "proposal_defeated"), proposal_id),
                (proposal.votes_for, proposal.votes_against),
            );
        } else {
            proposal.status = ProposalStatus::Passed;
            env.events().publish(
                (Symbol::new(&env, "proposal_passed"), proposal_id),
                (proposal.votes_for, proposal.votes_against),
            );
        }

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
        env.storage().persistent().extend_ttl(
            &DataKey::Proposal(proposal_id),
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );

        Ok(proposal.status)
    }

    /// Queues a passed proposal for the configured timelock delay.
    ///
    /// Transitions proposal status from `Passed` to `Queued` and schedules execution at `eta`.
    pub fn queue_proposal(env: Env, proposal_id: u64) -> Result<u64, GovernanceError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        if proposal.status == ProposalStatus::Queued {
            return Ok(proposal.eta);
        }

        if proposal.status == ProposalStatus::Active {
            let status = Self::evaluate_proposal(env.clone(), proposal_id)?;
            if status != ProposalStatus::Passed {
                return Err(GovernanceError::PassingThresholdNotMet);
            }
            proposal = Self::get_proposal(env.clone(), proposal_id)?;
        }

        if proposal.status != ProposalStatus::Passed {
            return Err(GovernanceError::ProposalNotQueued);
        }

        let current_ledger = env.ledger().sequence() as u64;
        let delay = env
            .storage()
            .instance()
            .get(&DataKey::TimelockDelay)
            .unwrap_or(DEFAULT_TIMELOCK_DELAY) as u64;
        let eta = current_ledger
            .checked_add(delay)
            .ok_or(GovernanceError::ArithmeticOverflow)?;

        proposal.status = ProposalStatus::Queued;
        proposal.eta = eta;

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
        env.storage().persistent().extend_ttl(
            &DataKey::Proposal(proposal_id),
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );

        env.events()
            .publish((Symbol::new(&env, "proposal_queued"), proposal_id), eta);

        Ok(eta)
    }

    /// Executes a queued proposal after its timelock delay has elapsed.
    pub fn execute_proposal(env: Env, proposal_id: u64) -> Result<(), GovernanceError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        if proposal.status == ProposalStatus::Executed {
            return Err(GovernanceError::ProposalAlreadyExecuted);
        }

        if proposal.status != ProposalStatus::Queued {
            return Err(GovernanceError::ProposalNotQueued);
        }

        let current_ledger = env.ledger().sequence() as u64;
        if current_ledger < proposal.eta {
            return Err(GovernanceError::TimelockNotElapsed);
        }

        // Apply parameter mutations and staking/dispute/fee actions
        let gov_addr = env.current_contract_address();
        match &proposal.action {
            GovernableAction::SetVotingPeriod(period) => {
                env.storage().instance().set(&DataKey::VotingPeriod, period);
            }
            GovernableAction::SetTimelockDelay(delay) => {
                env.storage().instance().set(&DataKey::TimelockDelay, delay);
            }
            GovernableAction::SetQuorumBps(bps) => {
                env.storage().instance().set(&DataKey::QuorumBps, bps);
            }
            GovernableAction::SetProposalThreshold(thresh) => {
                env.storage()
                    .instance()
                    .set(&DataKey::ProposalThreshold, thresh);
            }
            GovernableAction::Slash(keeper, amount, reason, treasury) => {
                let args: soroban_sdk::Vec<Val> = vec![
                    &env,
                    gov_addr.into_val(&env),
                    keeper.into_val(&env),
                    (*amount).into_val(&env),
                    reason.into_val(&env),
                    treasury.into_val(&env),
                ];
                let registry: Address = env
                    .storage()
                    .instance()
                    .get(&DataKey::Registry)
                    .ok_or(GovernanceError::NotInitialized)?;
                match env.try_invoke_contract::<u64, soroban_sdk::Error>(
                    &registry,
                    &Symbol::new(&env, "slash"),
                    args,
                ) {
                    Ok(Ok(_slash_id)) => {}
                    Err(Ok(err)) => {
                        emit_proposal_exec_failed(&env, proposal_id, err.get_code());
                        return Err(GovernanceError::RegistryCallFailed);
                    }
                    _ => {
                        emit_proposal_exec_failed(
                            &env,
                            proposal_id,
                            GovernanceError::RegistryCallFailed as u32,
                        );
                        return Err(GovernanceError::RegistryCallFailed);
                    }
                }
            }
            GovernableAction::ResolveSlashAppeal(slash_id, uphold_appeal) => {
                let args: soroban_sdk::Vec<Val> = vec![
                    &env,
                    gov_addr.into_val(&env),
                    (*slash_id).into_val(&env),
                    (*uphold_appeal).into_val(&env),
                ];
                Self::internal_invoke_registry(&env, proposal_id, "resolve_slash_appeal", args)?;
            }
            GovernableAction::ResolveExecutionDispute(task_id, uphold_dispute) => {
                let args: soroban_sdk::Vec<Val> = vec![
                    &env,
                    gov_addr.into_val(&env),
                    (*task_id).into_val(&env),
                    (*uphold_dispute).into_val(&env),
                ];
                Self::internal_invoke_registry(
                    &env,
                    proposal_id,
                    "resolve_execution_dispute",
                    args,
                )?;
            }
            GovernableAction::SetMinStake(min_stake) => {
                let args: soroban_sdk::Vec<Val> =
                    vec![&env, gov_addr.into_val(&env), (*min_stake).into_val(&env)];
                Self::internal_invoke_registry(&env, proposal_id, "set_min_stake", args)?;
            }
            GovernableAction::SetDisputeWindow(ledgers) => {
                let args: soroban_sdk::Vec<Val> =
                    vec![&env, gov_addr.into_val(&env), (*ledgers).into_val(&env)];
                Self::internal_invoke_registry(&env, proposal_id, "set_dispute_window", args)?;
            }
            GovernableAction::SweepFees(treasury, amount) => {
                let args: soroban_sdk::Vec<Val> = vec![
                    &env,
                    gov_addr.into_val(&env),
                    treasury.into_val(&env),
                    (*amount).into_val(&env),
                ];
                Self::internal_invoke_registry(&env, proposal_id, "sweep_fees", args)?;
            }
            _ => {}
        }

        proposal.status = ProposalStatus::Executed;

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
        env.storage().persistent().extend_ttl(
            &DataKey::Proposal(proposal_id),
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );

        env.events()
            .publish((Symbol::new(&env, "proposal_executed"), proposal_id), ());

        Ok(())
    }

    /// Cancels an `Active`, `Passed`, or `Queued` proposal before execution.
    ///
    /// Authorized for `proposal.proposer` or the stored governance `admin`
    /// (emergency veto). `Executed`, `Defeated`, and already-`Cancelled`
    /// proposals cannot be cancelled.
    pub fn cancel_proposal(
        env: Env,
        caller: Address,
        proposal_id: u64,
    ) -> Result<(), GovernanceError> {
        caller.require_auth();

        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(GovernanceError::NotInitialized)?;

        if caller != proposal.proposer && caller != admin {
            return Err(GovernanceError::Unauthorized);
        }

        match proposal.status {
            ProposalStatus::Active | ProposalStatus::Passed | ProposalStatus::Queued => {}
            ProposalStatus::Executed => return Err(GovernanceError::ProposalAlreadyExecuted),
            ProposalStatus::Defeated | ProposalStatus::Cancelled => {
                return Err(GovernanceError::ProposalNotCancellable);
            }
        }

        proposal.status = ProposalStatus::Cancelled;

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
        env.storage().persistent().extend_ttl(
            &DataKey::Proposal(proposal_id),
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_LEDGERS,
        );

        emit_proposal_cancelled(&env, proposal_id);

        Ok(())
    }

    /// Returns the remaining delay (in ledgers) before a queued proposal can be executed.
    pub fn get_remaining_delay(env: Env, proposal_id: u64) -> Result<u64, GovernanceError> {
        let proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Queued {
            return Err(GovernanceError::ProposalNotQueued);
        }

        let current_ledger = env.ledger().sequence() as u64;
        Ok(proposal.eta.saturating_sub(current_ledger))
    }

    /// Returns whether `proposal_id` is queued and its timelock has elapsed.
    pub fn is_executable(env: Env, proposal_id: u64) -> Result<bool, GovernanceError> {
        let proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Queued {
            return Ok(false);
        }

        let current_ledger = env.ledger().sequence() as u64;
        Ok(current_ledger >= proposal.eta)
    }

    /// Returns whether the participating votes on `proposal_id` have met the quorum threshold.
    pub fn is_quorum_met(env: Env, proposal_id: u64) -> Result<bool, GovernanceError> {
        let proposal = Self::get_proposal(env.clone(), proposal_id)?;
        let total_votes = proposal
            .votes_for
            .checked_add(proposal.votes_against)
            .and_then(|sum| sum.checked_add(proposal.votes_abstain))
            .ok_or(GovernanceError::ArithmeticOverflow)?;
        let quorum = Self::quorum_threshold(env);
        Ok(total_votes >= quorum)
    }

    /// Returns whether the votes in favor exceed the votes against on `proposal_id`.
    pub fn is_passing_threshold_met(env: Env, proposal_id: u64) -> Result<bool, GovernanceError> {
        let proposal = Self::get_proposal(env, proposal_id)?;
        Ok(proposal.votes_for > proposal.votes_against)
    }

    /// Returns the deterministic status of `proposal_id` evaluated at current ledger sequence.
    pub fn get_proposal_status(
        env: Env,
        proposal_id: u64,
    ) -> Result<ProposalStatus, GovernanceError> {
        let proposal = Self::get_proposal(env.clone(), proposal_id)?;
        if proposal.status != ProposalStatus::Active {
            return Ok(proposal.status);
        }
        let current_ledger = env.ledger().sequence() as u64;
        if current_ledger <= proposal.voting_end {
            return Ok(ProposalStatus::Active);
        }
        let total_votes = proposal
            .votes_for
            .checked_add(proposal.votes_against)
            .and_then(|sum| sum.checked_add(proposal.votes_abstain))
            .ok_or(GovernanceError::ArithmeticOverflow)?;
        let quorum = Self::quorum_threshold(env);
        if total_votes < quorum || proposal.votes_for <= proposal.votes_against {
            Ok(ProposalStatus::Defeated)
        } else {
            Ok(ProposalStatus::Passed)
        }
    }

    /// Returns the total token supply of KPRS.
    pub fn total_token_supply(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(100_000_000 * ONE_TOKEN)
    }

    /// Returns the minimum number of voting tokens required for quorum.
    pub fn quorum_threshold(env: Env) -> i128 {
        let total_supply = Self::total_token_supply(env.clone());
        let bps = Self::quorum_bps(env) as i128;
        (total_supply * bps) / 10_000
    }

    /// Read an account's KPRS token balance for governance checks.
    pub fn get_voting_power(env: Env, account: Address) -> Result<i128, GovernanceError> {
        Self::internal_get_voting_power(&env, &account)
    }

    /// Retrieves a proposal by its monotonic ID.
    pub fn get_proposal(env: Env, proposal_id: u64) -> Result<Proposal, GovernanceError> {
        env.storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(GovernanceError::ProposalNotFound)
    }

    /// Returns the total number of proposals created.
    pub fn proposal_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0)
    }

    /// Returns the configured proposal creation threshold.
    pub fn proposal_threshold(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::ProposalThreshold)
            .unwrap_or(DEFAULT_PROPOSAL_THRESHOLD)
    }

    /// Returns the configured voting period in ledgers.
    pub fn voting_period(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::VotingPeriod)
            .unwrap_or(DEFAULT_VOTING_PERIOD)
    }

    /// Returns the configured timelock delay in ledgers.
    pub fn timelock_delay(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::TimelockDelay)
            .unwrap_or(DEFAULT_TIMELOCK_DELAY)
    }

    /// Returns the configured quorum threshold in basis points.
    pub fn quorum_bps(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::QuorumBps)
            .unwrap_or(DEFAULT_QUORUM_BPS)
    }

    /// Returns the governance admin address.
    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }

    /// Returns the KPRS token contract address.
    pub fn kprs_token(env: Env) -> Address {
        env.storage().instance().get(&DataKey::KprsToken).unwrap()
    }

    /// Returns the registry contract address.
    pub fn registry(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Registry).unwrap()
    }

    /// Accepts admin control of `registry` from `current_admin` via a one-time
    /// migration handshake calling `registry.transfer_admin(current_admin, governance)`.
    pub fn accept_admin(
        env: Env,
        current_admin: Address,
        registry: Address,
    ) -> Result<(), GovernanceError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(GovernanceError::NotInitialized);
        }
        current_admin.require_auth();

        let args: soroban_sdk::Vec<Val> = vec![
            &env,
            current_admin.into_val(&env),
            env.current_contract_address().into_val(&env),
        ];
        match env.try_invoke_contract::<(), soroban_sdk::Error>(
            &registry,
            &Symbol::new(&env, "transfer_admin"),
            args,
        ) {
            Ok(Ok(())) => {
                env.storage()
                    .instance()
                    .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_LEDGERS);
                Ok(())
            }
            _ => Err(GovernanceError::RegistryCallFailed),
        }
    }

    /// Contract version identifier.
    pub fn version(_env: Env) -> u32 {
        VERSION
    }
}

impl GovernanceContract {
    fn internal_invoke_registry(
        env: &Env,
        proposal_id: u64,
        fn_name: &str,
        args: soroban_sdk::Vec<Val>,
    ) -> Result<(), GovernanceError> {
        let registry: Address = env
            .storage()
            .instance()
            .get(&DataKey::Registry)
            .ok_or(GovernanceError::NotInitialized)?;
        match env.try_invoke_contract::<(), soroban_sdk::Error>(
            &registry,
            &Symbol::new(env, fn_name),
            args,
        ) {
            Ok(Ok(())) => Ok(()),
            Err(Ok(err)) => {
                emit_proposal_exec_failed(env, proposal_id, err.get_code());
                Err(GovernanceError::RegistryCallFailed)
            }
            _ => {
                emit_proposal_exec_failed(
                    env,
                    proposal_id,
                    GovernanceError::RegistryCallFailed as u32,
                );
                Err(GovernanceError::RegistryCallFailed)
            }
        }
    }

    fn internal_get_voting_power(env: &Env, account: &Address) -> Result<i128, GovernanceError> {
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::KprsToken)
            .ok_or(GovernanceError::NotInitialized)?;

        let token_client = governance_token::GovernanceTokenClient::new(env, &token_addr);
        Ok(token_client.balance(account))
    }

    fn internal_get_voting_power_at(
        env: &Env,
        account: &Address,
        ledger: u32,
    ) -> Result<i128, GovernanceError> {
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::KprsToken)
            .ok_or(GovernanceError::NotInitialized)?;

        let token_client = governance_token::GovernanceTokenClient::new(env, &token_addr);
        Ok(token_client.balance_at(account, &ledger))
    }

    fn internal_validate_action(action: &GovernableAction) -> Result<(), GovernanceError> {
        match action {
            GovernableAction::SetFeeBps(bps) => {
                if *bps > 10_000 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetMinReward(min) => {
                if *min < 0 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetReputationFloor(floor) => {
                if *floor > 10_000 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::AddTreasuryRecipient(_addr, shares_bps) => {
                if *shares_bps == 0 || *shares_bps > 10_000 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::UpdateTreasuryShares(_addr, new_shares_bps) => {
                if *new_shares_bps == 0 || *new_shares_bps > 10_000 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetVotingPeriod(period) => {
                // 14_400..=201_600 ledgers (1 to 14 days)
                if !(14_400..=201_600).contains(period) {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetTimelockDelay(delay) => {
                // 14_400..=86_400 ledgers (1 to 6 days)
                if !(14_400..=86_400).contains(delay) {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetQuorumBps(bps) => {
                // 100..=2_000 (1% to 20%)
                if !(100..=2_000).contains(bps) {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetProposalThreshold(thresh) => {
                if *thresh < 0 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::Slash(_keeper, amount, _reason, _treasury) => {
                if *amount <= 0 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SetMinStake(min_stake) => {
                if *min_stake < 0 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::SweepFees(_treasury, amount) => {
                if *amount <= 0 {
                    return Err(GovernanceError::InvalidParameterValue);
                }
            }
            GovernableAction::PauseRegistry
            | GovernableAction::UnpauseRegistry
            | GovernableAction::ResolveSlashAppeal(_, _)
            | GovernableAction::ResolveExecutionDispute(_, _)
            | GovernableAction::SetDisputeWindow(_)
            | GovernableAction::RemoveTreasuryRecipient(_)
            | GovernableAction::PauseTreasury
            | GovernableAction::UnpauseTreasury
            | GovernableAction::UpgradeRegistry(_)
            | GovernableAction::UpgradeTreasury(_) => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod test;
