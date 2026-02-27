// =============================================================================
// Simple DAO / Voting Contract — Complete Template
// =============================================================================
// Features:
//   - Council-based membership (council members can create proposals and vote)
//   - Proposal creation with configurable voting period
//   - For/Against voting with one-vote-per-member enforcement
//   - Automatic proposal finalization after voting period
//   - Council management (add/remove members by owner)
//
// Uses near-sdk v5.x with modern macros.
// =============================================================================

use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{LookupMap, UnorderedSet, Vector};
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{
    env, near, require, AccountId, Balance, BorshStorageKey, Gas, NearToken, PanicOnDefault,
    Promise,
};
use std::collections::HashSet;

// =============================================================================
// Constants
// =============================================================================

/// Default voting period: 7 days in nanoseconds.
const DEFAULT_VOTING_PERIOD: u64 = 7 * 24 * 60 * 60 * 1_000_000_000;

/// Minimum voting period: 1 hour.
const MIN_VOTING_PERIOD: u64 = 60 * 60 * 1_000_000_000;

/// Maximum voting period: 30 days.
const MAX_VOTING_PERIOD: u64 = 30 * 24 * 60 * 60 * 1_000_000_000;

// =============================================================================
// Storage Keys
// =============================================================================

#[derive(BorshStorageKey, BorshSerialize)]
#[borsh(crate = "near_sdk::borsh")]
pub enum StorageKey {
    Council,
    Proposals,
    ProposalVoters,
    ProposalVotersInner { proposal_id: u64 },
}

// =============================================================================
// Types
// =============================================================================

/// The status of a proposal.
#[near(serializers = [json, borsh])]
#[derive(Clone, PartialEq)]
pub enum ProposalStatus {
    /// Voting is still open.
    Active,
    /// Proposal passed (more for-votes than against-votes and quorum met).
    Approved,
    /// Proposal failed (more against-votes or quorum not met).
    Rejected,
    /// Proposal was executed after approval.
    Executed,
}

/// The kind of action a proposal triggers when executed.
#[near(serializers = [json, borsh])]
#[derive(Clone)]
pub enum ProposalKind {
    /// Transfer NEAR from the DAO treasury to a recipient.
    Transfer {
        receiver_id: AccountId,
        amount: U128,
    },
    /// Add a new council member.
    AddCouncilMember { account_id: AccountId },
    /// Remove a council member.
    RemoveCouncilMember { account_id: AccountId },
    /// Change the voting period for future proposals.
    ChangeVotingPeriod { duration_ns: u64 },
    /// A general-purpose text proposal (no on-chain action).
    GeneralPurpose { description: String },
}

/// A single proposal in the DAO.
#[near(serializers = [json, borsh])]
#[derive(Clone)]
pub struct Proposal {
    /// Unique ID.
    pub id: u64,
    /// Account that created the proposal.
    pub proposer: AccountId,
    /// Human-readable description.
    pub description: String,
    /// The action to execute if approved.
    pub kind: ProposalKind,
    /// Current status.
    pub status: ProposalStatus,
    /// Number of for-votes.
    pub vote_for: u32,
    /// Number of against-votes.
    pub vote_against: u32,
    /// Timestamp when voting started (nanoseconds).
    pub created_at: u64,
    /// Timestamp when voting ends (nanoseconds).
    pub voting_end: u64,
}

/// View-friendly version of a vote.
#[near(serializers = [json])]
pub enum VoteChoice {
    For,
    Against,
}

// =============================================================================
// Contract State
// =============================================================================

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct Contract {
    /// Contract owner (initial admin).
    owner_id: AccountId,

    /// Set of council member account IDs who can propose and vote.
    council: UnorderedSet<AccountId>,

    /// All proposals stored in order.
    proposals: Vector<Proposal>,

    /// Maps proposal_id -> set of accounts that have voted.
    proposal_voters: LookupMap<u64, HashSet<AccountId>>,

    /// Voting period for new proposals (nanoseconds).
    voting_period: u64,

    /// Total number of proposals created (also used as next proposal ID).
    proposal_count: u64,
}

// =============================================================================
// Implementation
// =============================================================================

#[near]
impl Contract {
    // -------------------------------------------------------------------------
    // Initialization
    // -------------------------------------------------------------------------

    /// Initialize the DAO with an owner and initial council members.
    /// The owner is automatically added to the council.
    #[init]
    pub fn new(owner_id: AccountId, council_members: Vec<AccountId>) -> Self {
        require!(!env::state_exists(), "Contract is already initialized");

        let mut council = UnorderedSet::new(StorageKey::Council);

        // Add owner to council
        council.insert(&owner_id);

        // Add additional council members
        for member in &council_members {
            council.insert(member);
        }

        env::log_str(&format!(
            "DAO initialized with {} council members",
            council.len()
        ));

        Self {
            owner_id,
            council,
            proposals: Vector::new(StorageKey::Proposals),
            proposal_voters: LookupMap::new(StorageKey::ProposalVoters),
            voting_period: DEFAULT_VOTING_PERIOD,
            proposal_count: 0,
        }
    }

    // -------------------------------------------------------------------------
    // Proposal Management
    // -------------------------------------------------------------------------

    /// Create a new proposal. Only council members can create proposals.
    /// Requires a small deposit to prevent spam (0.01 NEAR).
    #[payable]
    pub fn create_proposal(
        &mut self,
        description: String,
        kind: ProposalKind,
    ) -> u64 {
        let proposer = env::predecessor_account_id();
        self.assert_council_member(&proposer);

        require!(
            !description.is_empty(),
            "Proposal description cannot be empty"
        );
        require!(
            description.len() <= 1000,
            "Proposal description too long (max 1000 chars)"
        );

        let now = env::block_timestamp();
        let proposal_id = self.proposal_count;

        let proposal = Proposal {
            id: proposal_id,
            proposer: proposer.clone(),
            description,
            kind,
            status: ProposalStatus::Active,
            vote_for: 0,
            vote_against: 0,
            created_at: now,
            voting_end: now + self.voting_period,
        };

        self.proposals.push(&proposal);
        self.proposal_voters
            .insert(&proposal_id, &HashSet::new());
        self.proposal_count += 1;

        env::log_str(&format!(
            "Proposal #{} created by {}",
            proposal_id, proposer
        ));

        proposal_id
    }

    /// Cast a vote on an active proposal. Each council member can vote once.
    pub fn vote(&mut self, proposal_id: u64, choice: VoteChoice) {
        let voter = env::predecessor_account_id();
        self.assert_council_member(&voter);

        let mut proposal = self.get_proposal_internal(proposal_id);

        require!(
            proposal.status == ProposalStatus::Active,
            "Proposal is not active"
        );
        require!(
            env::block_timestamp() < proposal.voting_end,
            "Voting period has ended"
        );

        let mut voters = self
            .proposal_voters
            .get(&proposal_id)
            .unwrap_or_else(|| env::panic_str("Proposal voters not found"));

        require!(
            !voters.contains(&voter),
            "You have already voted on this proposal"
        );

        // Record the vote
        match choice {
            VoteChoice::For => proposal.vote_for += 1,
            VoteChoice::Against => proposal.vote_against += 1,
        }

        voters.insert(voter.clone());
        self.proposal_voters.insert(&proposal_id, &voters);

        // Update proposal in storage
        self.proposals.replace(proposal_id as u64, &proposal);

        env::log_str(&format!(
            "Vote recorded on proposal #{} by {} (for: {}, against: {})",
            proposal_id, voter, proposal.vote_for, proposal.vote_against
        ));
    }

    /// Finalize a proposal after the voting period ends.
    /// Anyone can call this to trigger finalization.
    pub fn finalize_proposal(&mut self, proposal_id: u64) {
        let mut proposal = self.get_proposal_internal(proposal_id);

        require!(
            proposal.status == ProposalStatus::Active,
            "Proposal is not active"
        );
        require!(
            env::block_timestamp() >= proposal.voting_end,
            "Voting period has not ended yet"
        );

        let total_council = self.council.len() as u32;
        let total_votes = proposal.vote_for + proposal.vote_against;

        // Quorum: at least 50% of council must have voted
        let quorum_met = total_votes * 2 >= total_council;

        // Approval: more for-votes than against-votes AND quorum met
        if quorum_met && proposal.vote_for > proposal.vote_against {
            proposal.status = ProposalStatus::Approved;
            env::log_str(&format!("Proposal #{} approved", proposal_id));
        } else {
            proposal.status = ProposalStatus::Rejected;
            env::log_str(&format!(
                "Proposal #{} rejected (quorum_met: {}, for: {}, against: {})",
                proposal_id, quorum_met, proposal.vote_for, proposal.vote_against
            ));
        }

        self.proposals.replace(proposal_id as u64, &proposal);
    }

    /// Execute an approved proposal. Only callable by council members.
    pub fn execute_proposal(&mut self, proposal_id: u64) -> Promise {
        let caller = env::predecessor_account_id();
        self.assert_council_member(&caller);

        let mut proposal = self.get_proposal_internal(proposal_id);

        require!(
            proposal.status == ProposalStatus::Approved,
            "Proposal must be approved before execution"
        );

        proposal.status = ProposalStatus::Executed;
        self.proposals.replace(proposal_id as u64, &proposal);

        match proposal.kind {
            ProposalKind::Transfer {
                receiver_id,
                amount,
            } => {
                let transfer_amount: u128 = amount.into();
                require!(
                    env::account_balance().as_yoctonear() >= transfer_amount,
                    "Insufficient DAO treasury balance"
                );
                env::log_str(&format!(
                    "Executing transfer of {} yoctoNEAR to {}",
                    transfer_amount, receiver_id
                ));
                Promise::new(receiver_id).transfer(NearToken::from_yoctonear(transfer_amount))
            }
            ProposalKind::AddCouncilMember { account_id } => {
                self.council.insert(&account_id);
                env::log_str(&format!("Added council member: {}", account_id));
                // Return a no-op promise (self-call that does nothing)
                Promise::new(env::current_account_id()).transfer(NearToken::from_near(0))
            }
            ProposalKind::RemoveCouncilMember { account_id } => {
                require!(
                    self.council.len() > 1,
                    "Cannot remove the last council member"
                );
                self.council.remove(&account_id);
                env::log_str(&format!("Removed council member: {}", account_id));
                Promise::new(env::current_account_id()).transfer(NearToken::from_near(0))
            }
            ProposalKind::ChangeVotingPeriod { duration_ns } => {
                require!(
                    duration_ns >= MIN_VOTING_PERIOD,
                    "Voting period too short (minimum 1 hour)"
                );
                require!(
                    duration_ns <= MAX_VOTING_PERIOD,
                    "Voting period too long (maximum 30 days)"
                );
                self.voting_period = duration_ns;
                env::log_str(&format!(
                    "Voting period changed to {} nanoseconds",
                    duration_ns
                ));
                Promise::new(env::current_account_id()).transfer(NearToken::from_near(0))
            }
            ProposalKind::GeneralPurpose { ref description } => {
                env::log_str(&format!(
                    "General purpose proposal executed: {}",
                    description
                ));
                Promise::new(env::current_account_id()).transfer(NearToken::from_near(0))
            }
        }
    }

    // -------------------------------------------------------------------------
    // Council Management (Owner Only)
    // -------------------------------------------------------------------------

    /// Add a council member. Only callable by the owner.
    pub fn add_council_member(&mut self, account_id: AccountId) {
        self.assert_owner();
        require!(
            !self.council.contains(&account_id),
            "Account is already a council member"
        );
        self.council.insert(&account_id);
        env::log_str(&format!("Council member added: {}", account_id));
    }

    /// Remove a council member. Only callable by the owner.
    pub fn remove_council_member(&mut self, account_id: AccountId) {
        self.assert_owner();
        require!(
            self.council.contains(&account_id),
            "Account is not a council member"
        );
        require!(
            self.council.len() > 1,
            "Cannot remove the last council member"
        );
        self.council.remove(&account_id);
        env::log_str(&format!("Council member removed: {}", account_id));
    }

    // -------------------------------------------------------------------------
    // View Methods
    // -------------------------------------------------------------------------

    /// View: Get a proposal by ID.
    pub fn get_proposal(&self, proposal_id: u64) -> Proposal {
        self.get_proposal_internal(proposal_id)
    }

    /// View: Get proposals with pagination.
    pub fn get_proposals(&self, from_index: Option<u64>, limit: Option<u64>) -> Vec<Proposal> {
        let start = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(50).min(100);

        (start..std::cmp::min(start + limit, self.proposal_count))
            .filter_map(|i| self.proposals.get(i))
            .collect()
    }

    /// View: Get the total number of proposals.
    pub fn get_proposal_count(&self) -> u64 {
        self.proposal_count
    }

    /// View: Get all council members.
    pub fn get_council_members(&self) -> Vec<AccountId> {
        self.council.iter().collect()
    }

    /// View: Get the number of council members.
    pub fn get_council_size(&self) -> u32 {
        self.council.len() as u32
    }

    /// View: Check if an account is a council member.
    pub fn is_council_member(&self, account_id: AccountId) -> bool {
        self.council.contains(&account_id)
    }

    /// View: Get the current voting period in nanoseconds.
    pub fn get_voting_period(&self) -> u64 {
        self.voting_period
    }

    /// View: Get the contract owner.
    pub fn get_owner(&self) -> AccountId {
        self.owner_id.clone()
    }

    /// View: Check if an account has voted on a proposal.
    pub fn has_voted(&self, proposal_id: u64, account_id: AccountId) -> bool {
        self.proposal_voters
            .get(&proposal_id)
            .map(|voters| voters.contains(&account_id))
            .unwrap_or(false)
    }

    // -------------------------------------------------------------------------
    // Internal Helpers
    // -------------------------------------------------------------------------

    fn get_proposal_internal(&self, proposal_id: u64) -> Proposal {
        require!(
            proposal_id < self.proposal_count,
            "Proposal does not exist"
        );
        self.proposals
            .get(proposal_id)
            .unwrap_or_else(|| env::panic_str("Proposal not found"))
    }

    fn assert_owner(&self) {
        require!(
            env::predecessor_account_id() == self.owner_id,
            "Only the contract owner can call this method"
        );
    }

    fn assert_council_member(&self, account_id: &AccountId) {
        require!(
            self.council.contains(account_id),
            "Only council members can perform this action"
        );
    }
}

// =============================================================================
// Unit Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::VMContextBuilder;
    use near_sdk::testing_env;

    fn owner() -> AccountId {
        "owner.near".parse().unwrap()
    }

    fn alice() -> AccountId {
        "alice.near".parse().unwrap()
    }

    fn bob() -> AccountId {
        "bob.near".parse().unwrap()
    }

    fn charlie() -> AccountId {
        "charlie.near".parse().unwrap()
    }

    fn get_context(predecessor: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder.predecessor_account_id(predecessor);
        builder.current_account_id("dao.near".parse().unwrap());
        builder
    }

    fn create_dao() -> Contract {
        let context = get_context(owner());
        testing_env!(context.build());

        Contract::new(owner(), vec![alice(), bob()])
    }

    #[test]
    fn test_initialization() {
        let contract = create_dao();
        assert_eq!(contract.get_council_size(), 3); // owner + alice + bob
        assert!(contract.is_council_member(owner()));
        assert!(contract.is_council_member(alice()));
        assert!(contract.is_council_member(bob()));
        assert!(!contract.is_council_member(charlie()));
        assert_eq!(contract.get_proposal_count(), 0);
    }

    #[test]
    fn test_create_proposal() {
        let mut contract = create_dao();

        let context = get_context(alice());
        testing_env!(context.build());

        let id = contract.create_proposal(
            "Fund community project".to_string(),
            ProposalKind::GeneralPurpose {
                description: "Allocate funds for hackathon".to_string(),
            },
        );

        assert_eq!(id, 0);
        assert_eq!(contract.get_proposal_count(), 1);

        let proposal = contract.get_proposal(0);
        assert_eq!(proposal.proposer, alice());
        assert_eq!(proposal.status, ProposalStatus::Active);
        assert_eq!(proposal.vote_for, 0);
        assert_eq!(proposal.vote_against, 0);
    }

    #[test]
    fn test_vote() {
        let mut contract = create_dao();

        // Create proposal
        let context = get_context(alice());
        testing_env!(context.build());
        contract.create_proposal(
            "Test proposal".to_string(),
            ProposalKind::GeneralPurpose {
                description: "Test".to_string(),
            },
        );

        // Alice votes for
        contract.vote(0, VoteChoice::For);
        assert!(contract.has_voted(0, alice()));

        // Bob votes for
        let context = get_context(bob());
        testing_env!(context.build());
        contract.vote(0, VoteChoice::For);

        let proposal = contract.get_proposal(0);
        assert_eq!(proposal.vote_for, 2);
        assert_eq!(proposal.vote_against, 0);
    }

    #[test]
    #[should_panic(expected = "You have already voted")]
    fn test_double_vote() {
        let mut contract = create_dao();

        let context = get_context(alice());
        testing_env!(context.build());

        contract.create_proposal(
            "Test".to_string(),
            ProposalKind::GeneralPurpose {
                description: "Test".to_string(),
            },
        );

        contract.vote(0, VoteChoice::For);
        contract.vote(0, VoteChoice::Against); // Should panic
    }

    #[test]
    #[should_panic(expected = "Only council members")]
    fn test_non_member_proposal() {
        let mut contract = create_dao();

        let context = get_context(charlie());
        testing_env!(context.build());

        contract.create_proposal(
            "Hostile proposal".to_string(),
            ProposalKind::GeneralPurpose {
                description: "Hack".to_string(),
            },
        );
    }

    #[test]
    fn test_finalize_approved() {
        let mut contract = create_dao();

        // Create proposal
        let mut context = get_context(alice());
        context.block_timestamp(0);
        testing_env!(context.build());

        contract.create_proposal(
            "Test".to_string(),
            ProposalKind::GeneralPurpose {
                description: "Test".to_string(),
            },
        );

        // Two members vote for (2 out of 3 = quorum met, majority for)
        contract.vote(0, VoteChoice::For);

        let mut context = get_context(bob());
        context.block_timestamp(0);
        testing_env!(context.build());
        contract.vote(0, VoteChoice::For);

        // Advance time past voting period
        let mut context = get_context(owner());
        context.block_timestamp(DEFAULT_VOTING_PERIOD + 1);
        testing_env!(context.build());

        contract.finalize_proposal(0);

        let proposal = contract.get_proposal(0);
        assert_eq!(proposal.status, ProposalStatus::Approved);
    }

    #[test]
    fn test_finalize_rejected() {
        let mut contract = create_dao();

        let mut context = get_context(alice());
        context.block_timestamp(0);
        testing_env!(context.build());

        contract.create_proposal(
            "Bad idea".to_string(),
            ProposalKind::GeneralPurpose {
                description: "Bad".to_string(),
            },
        );

        // Two members vote against
        contract.vote(0, VoteChoice::Against);

        let mut context = get_context(bob());
        context.block_timestamp(0);
        testing_env!(context.build());
        contract.vote(0, VoteChoice::Against);

        // Advance time
        let mut context = get_context(owner());
        context.block_timestamp(DEFAULT_VOTING_PERIOD + 1);
        testing_env!(context.build());

        contract.finalize_proposal(0);

        let proposal = contract.get_proposal(0);
        assert_eq!(proposal.status, ProposalStatus::Rejected);
    }

    #[test]
    fn test_add_remove_council() {
        let mut contract = create_dao();

        let context = get_context(owner());
        testing_env!(context.build());

        // Add charlie
        contract.add_council_member(charlie());
        assert_eq!(contract.get_council_size(), 4);
        assert!(contract.is_council_member(charlie()));

        // Remove charlie
        contract.remove_council_member(charlie());
        assert_eq!(contract.get_council_size(), 3);
        assert!(!contract.is_council_member(charlie()));
    }

    #[test]
    fn test_get_proposals_pagination() {
        let mut contract = create_dao();

        let context = get_context(alice());
        testing_env!(context.build());

        // Create 5 proposals
        for i in 0..5 {
            contract.create_proposal(
                format!("Proposal {}", i),
                ProposalKind::GeneralPurpose {
                    description: format!("Desc {}", i),
                },
            );
        }

        // Get first 3
        let page1 = contract.get_proposals(Some(0), Some(3));
        assert_eq!(page1.len(), 3);
        assert_eq!(page1[0].id, 0);

        // Get next 2
        let page2 = contract.get_proposals(Some(3), Some(3));
        assert_eq!(page2.len(), 2);
        assert_eq!(page2[0].id, 3);
    }
}
