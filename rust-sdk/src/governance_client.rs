//! High-level typed client for the Governance Soroban contract.
//!
//! Mirrors `rust-sdk/src/treasury_client.rs` and `rust-sdk/src/client.rs` shapes,
//! providing strongly-typed entrypoints, views, and contract error decoding.

use crate::client::ClientError;
use crate::signing::TransactionSigner;
pub use governance::{
    GovernableAction, GovernanceContractClient, GovernanceError, Proposal, ProposalStatus,
    VoteChoice,
};
use soroban_sdk::{Address, Env};

fn alloc_format_error<E: core::fmt::Debug>(err: E) -> String {
    format!("{err:?}")
}

/// Extracts the contract error code from a `Error(Contract, #N)` debug string.
fn contract_error_code(message: &str) -> Option<u32> {
    let marker = "Error(Contract, #";
    let start = message.find(marker)? + marker.len();
    let rest = &message[start..];
    let end = rest.find(')')?;
    rest[..end].parse().ok()
}

/// Maps a governance contract call failure to a `ClientError` that carries the
/// typed `GovernanceError` discriminant as `Error(Contract, #N)`.
fn governance_call_error(err: Result<GovernanceError, soroban_sdk::InvokeError>) -> ClientError {
    let message = match err {
        Ok(governance_error) => alloc_format_error(soroban_sdk::Error::from(governance_error)),
        Err(invoke_error) => alloc_format_error(invoke_error),
    };
    ClientError::ContractError(message)
}

/// Maps a governance view failure to a `ClientError` preserving contract error codes.
fn governance_view_error(err: Result<soroban_sdk::Error, soroban_sdk::InvokeError>) -> ClientError {
    let message = match err {
        Ok(error) => alloc_format_error(error),
        Err(invoke_error) => alloc_format_error(invoke_error),
    };
    ClientError::ContractError(message)
}

/// Decodes typed `GovernanceError` from a `ClientError` if available.
pub fn decode_governance_error(err: &ClientError) -> Option<GovernanceError> {
    let message = match err.root() {
        ClientError::ContractError(message) => message.as_str(),
        _ => return None,
    };
    let code = contract_error_code(message)?;
    GovernanceError::try_from(soroban_sdk::Error::from_contract_error(code)).ok()
}

/// High-level client wrapping all governance contract interactions.
pub struct GovernanceClient<'a, S: TransactionSigner> {
    pub env: &'a Env,
    pub contract_id: Address,
    pub signer: &'a S,
}

impl<'a, S: TransactionSigner> GovernanceClient<'a, S> {
    pub fn new(env: &'a Env, contract_id: Address, signer: &'a S) -> Self {
        Self {
            env,
            contract_id,
            signer,
        }
    }

    /// Access the raw generated contract client.
    pub fn raw(&self) -> GovernanceContractClient<'_> {
        GovernanceContractClient::new(self.env, &self.contract_id)
    }

    /// Initializes the governance contract with admin, KPRS token address, and registry address.
    pub fn initialize(&self, kprs_token: &Address, registry: &Address) -> Result<(), ClientError> {
        self.raw()
            .try_initialize(&self.signer.address(), kprs_token, registry)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Creates a new governance proposal (starts in `Active` status).
    pub fn create_proposal(&self, action: &GovernableAction) -> Result<u64, ClientError> {
        self.raw()
            .try_create_proposal(&self.signer.address(), action)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Casts a vote on an active proposal.
    pub fn vote(&self, proposal_id: u64, choice: &VoteChoice) -> Result<(), ClientError> {
        self.raw()
            .try_vote(&self.signer.address(), &proposal_id, choice)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Evaluates a proposal once its voting period has ended.
    pub fn evaluate_proposal(&self, proposal_id: u64) -> Result<ProposalStatus, ClientError> {
        self.raw()
            .try_evaluate_proposal(&proposal_id)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Queues a passed proposal for timelocked execution and returns its ETA ledger.
    pub fn queue_proposal(&self, proposal_id: u64) -> Result<u64, ClientError> {
        self.raw()
            .try_queue_proposal(&proposal_id)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Executes a passed, queued proposal whose timelock has elapsed against the registry.
    pub fn execute_proposal(&self, proposal_id: u64) -> Result<(), ClientError> {
        self.raw()
            .try_execute_proposal(&proposal_id)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    // ── Read-only views ──────────────────────────────────────────────────────

    /// Semantic version of the governance contract logic.
    pub fn version(&self) -> u32 {
        self.raw().version()
    }

    /// Returns the contract admin address.
    pub fn admin(&self) -> Result<Option<Address>, ClientError> {
        self.raw()
            .try_admin()
            .map_err(governance_view_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Returns the configured KPRS governance token address.
    pub fn kprs_token(&self) -> Result<Option<Address>, ClientError> {
        self.raw()
            .try_kprs_token()
            .map_err(governance_view_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Returns the configured KeeperRegistry address.
    pub fn registry(&self) -> Result<Option<Address>, ClientError> {
        self.raw()
            .try_registry()
            .map_err(governance_view_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Reads voting power from the configured KPRS token contract for an account.
    pub fn get_voting_power(&self, account: &Address) -> Result<i128, ClientError> {
        self.raw()
            .try_get_voting_power(account)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }

    /// Retrieves a proposal by its unique ID.
    pub fn get_proposal(&self, proposal_id: u64) -> Result<Proposal, ClientError> {
        self.raw()
            .try_get_proposal(&proposal_id)
            .map_err(governance_call_error)?
            .map_err(|e| ClientError::ContractError(alloc_format_error(e)))
    }
}
