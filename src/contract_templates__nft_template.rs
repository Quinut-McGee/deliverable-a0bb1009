// =============================================================================
// NEP-171 Non-Fungible Token — Complete Template
// =============================================================================
// Implements: NEP-171 (Core), NEP-177 (Metadata), NEP-178 (Approval),
//             NEP-181 (Enumeration)
//
// This is a production-ready NFT contract using near-sdk v5.x.
// Supports minting, transferring, approving, and enumerating tokens.
// =============================================================================

use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{LookupMap, UnorderedMap, UnorderedSet};
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{
    env, near, require, AccountId, Balance, BorshStorageKey, Gas, NearToken, PanicOnDefault,
    Promise, PromiseOrValue, PromiseResult,
};
use std::collections::HashMap;

// =============================================================================
// Type Aliases
// =============================================================================

pub type TokenId = String;

// =============================================================================
// Constants
// =============================================================================

const GAS_FOR_RESOLVE_TRANSFER: Gas = Gas::from_tgas(5);
const GAS_FOR_NFT_ON_TRANSFER: Gas = Gas::from_tgas(25);
const STORAGE_PRICE_PER_BYTE: Balance = 10_000_000_000_000_000_000;
/// Minimum storage deposit required for minting (covers metadata + ownership data).
const MINT_STORAGE_COST: Balance = 6_000 * STORAGE_PRICE_PER_BYTE; // ~0.06 NEAR

// =============================================================================
// Storage Keys
// =============================================================================

#[derive(BorshStorageKey, BorshSerialize)]
#[borsh(crate = "near_sdk::borsh")]
pub enum StorageKey {
    TokensById,
    TokenMetadataById,
    TokensPerOwner,
    TokensPerOwnerInner { account_hash: Vec<u8> },
    Approvals,
    ApprovalsInner { token_hash: Vec<u8> },
}

// =============================================================================
// Metadata Types (NEP-177)
// =============================================================================

/// Contract-level NFT metadata.
#[near(serializers = [json, borsh])]
#[derive(Clone)]
pub struct NFTContractMetadata {
    pub spec: String,
    pub name: String,
    pub symbol: String,
    pub icon: Option<String>,
    pub base_uri: Option<String>,
    pub reference: Option<String>,
    pub reference_hash: Option<Vec<u8>>,
}

/// Per-token metadata.
#[near(serializers = [json, borsh])]
#[derive(Clone)]
pub struct TokenMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub media: Option<String>,
    pub media_hash: Option<Vec<u8>>,
    pub copies: Option<u64>,
    pub issued_at: Option<String>,
    pub expires_at: Option<String>,
    pub starts_at: Option<String>,
    pub updated_at: Option<String>,
    pub extra: Option<String>,
    pub reference: Option<String>,
    pub reference_hash: Option<Vec<u8>>,
}

// =============================================================================
// Token Type (returned by view methods)
// =============================================================================

/// A full token object returned by nft_token and enumeration methods.
#[near(serializers = [json])]
pub struct Token {
    pub token_id: TokenId,
    pub owner_id: AccountId,
    pub metadata: Option<TokenMetadata>,
    pub approved_account_ids: Option<HashMap<AccountId, u64>>,
}

// =============================================================================
// Internal Token Owner Record
// =============================================================================

/// Stored per token_id — tracks the owner and the next approval ID.
#[near(serializers = [borsh])]
pub struct TokenOwner {
    pub owner_id: AccountId,
    pub next_approval_id: u64,
}

// =============================================================================
// Contract State
// =============================================================================

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct Contract {
    /// Contract owner (can mint tokens).
    owner_id: AccountId,

    /// Contract-level metadata.
    metadata: NFTContractMetadata,

    /// Maps token_id -> TokenOwner (owner + approval counter).
    tokens_by_id: UnorderedMap<TokenId, TokenOwner>,

    /// Maps token_id -> TokenMetadata.
    token_metadata_by_id: LookupMap<TokenId, TokenMetadata>,

    /// Maps account_id -> set of token_ids owned by that account.
    tokens_per_owner: LookupMap<AccountId, UnorderedSet<TokenId>>,

    /// Maps token_id -> map of approved_account_id -> approval_id.
    approvals: LookupMap<TokenId, HashMap<AccountId, u64>>,
}

// =============================================================================
// Core Implementation
// =============================================================================

#[near]
impl Contract {
    // -------------------------------------------------------------------------
    // Initialization
    // -------------------------------------------------------------------------

    /// Initialize the NFT contract with metadata.
    #[init]
    pub fn new(
        owner_id: AccountId,
        name: String,
        symbol: String,
        icon: Option<String>,
        base_uri: Option<String>,
    ) -> Self {
        require!(!env::state_exists(), "Contract is already initialized");

        Self {
            owner_id,
            metadata: NFTContractMetadata {
                spec: "nft-2.0.0".to_string(),
                name,
                symbol,
                icon,
                base_uri,
                reference: None,
                reference_hash: None,
            },
            tokens_by_id: UnorderedMap::new(StorageKey::TokensById),
            token_metadata_by_id: LookupMap::new(StorageKey::TokenMetadataById),
            tokens_per_owner: LookupMap::new(StorageKey::TokensPerOwner),
            approvals: LookupMap::new(StorageKey::Approvals),
        }
    }

    // -------------------------------------------------------------------------
    // Minting
    // -------------------------------------------------------------------------

    /// Mint a new NFT. Only callable by the contract owner.
    /// Requires an attached deposit to cover storage costs.
    #[payable]
    pub fn nft_mint(
        &mut self,
        token_id: TokenId,
        receiver_id: AccountId,
        token_metadata: TokenMetadata,
    ) {
        self.assert_owner();

        require!(
            env::attached_deposit().as_yoctonear() >= MINT_STORAGE_COST,
            format!("Requires at least {} yoctoNEAR for storage", MINT_STORAGE_COST)
        );

        require!(
            self.tokens_by_id.get(&token_id).is_none(),
            "Token ID already exists"
        );

        // Store the token owner record
        let token_owner = TokenOwner {
            owner_id: receiver_id.clone(),
            next_approval_id: 0,
        };
        self.tokens_by_id.insert(&token_id, &token_owner);

        // Store the metadata
        self.token_metadata_by_id.insert(&token_id, &token_metadata);

        // Add token to the owner's set
        self.internal_add_token_to_owner(&receiver_id, &token_id);

        // Initialize empty approvals for this token
        self.approvals.insert(&token_id, &HashMap::new());

        // Emit mint event (NEP-297)
        emit_nft_event("nft_mint", &[serde_json::json!({
            "owner_id": receiver_id,
            "token_ids": [token_id],
            "memo": null,
        })]);
    }

    // -------------------------------------------------------------------------
    // NEP-171: NFT Core
    // -------------------------------------------------------------------------

    /// Transfer an NFT to a receiver. Requires 1 yoctoNEAR for security.
    #[payable]
    pub fn nft_transfer(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
    ) {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR"
        );

        let sender_id = env::predecessor_account_id();
        self.internal_transfer(&sender_id, &receiver_id, &token_id, approval_id, memo);
    }

    /// Transfer an NFT and call `nft_on_transfer` on the receiver.
    #[payable]
    pub fn nft_transfer_call(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
        msg: String,
    ) -> PromiseOrValue<bool> {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR"
        );

        let sender_id = env::predecessor_account_id();
        self.internal_transfer(&sender_id, &receiver_id, &token_id, approval_id, memo);

        PromiseOrValue::Promise(
            Promise::new(receiver_id.clone())
                .function_call(
                    "nft_on_transfer".to_string(),
                    serde_json::to_vec(&serde_json::json!({
                        "sender_id": sender_id,
                        "previous_owner_id": sender_id,
                        "token_id": token_id,
                        "msg": msg,
                    }))
                    .unwrap(),
                    NearToken::from_near(0),
                    GAS_FOR_NFT_ON_TRANSFER,
                )
                .then(
                    Self::ext(env::current_account_id())
                        .with_static_gas(GAS_FOR_RESOLVE_TRANSFER)
                        .nft_resolve_transfer(sender_id, receiver_id, token_id),
                ),
        )
    }

    /// View: Get a token by ID.
    pub fn nft_token(&self, token_id: TokenId) -> Option<Token> {
        let token_owner = self.tokens_by_id.get(&token_id)?;
        let metadata = self.token_metadata_by_id.get(&token_id);
        let approved = self.approvals.get(&token_id);

        Some(Token {
            token_id,
            owner_id: token_owner.owner_id,
            metadata,
            approved_account_ids: approved,
        })
    }

    // -------------------------------------------------------------------------
    // NEP-177: NFT Metadata
    // -------------------------------------------------------------------------

    /// View: Get contract-level metadata.
    pub fn nft_metadata(&self) -> NFTContractMetadata {
        self.metadata.clone()
    }

    // -------------------------------------------------------------------------
    // NEP-178: Approval Management
    // -------------------------------------------------------------------------

    /// Approve an account to transfer a specific token on behalf of the owner.
    #[payable]
    pub fn nft_approve(
        &mut self,
        token_id: TokenId,
        account_id: AccountId,
        msg: Option<String>,
    ) -> Option<Promise> {
        require!(
            env::attached_deposit().as_yoctonear() >= 1,
            "Requires at least 1 yoctoNEAR"
        );

        let mut token_owner = self
            .tokens_by_id
            .get(&token_id)
            .unwrap_or_else(|| env::panic_str("Token not found"));

        require!(
            env::predecessor_account_id() == token_owner.owner_id,
            "Only the token owner can approve"
        );

        let approval_id = token_owner.next_approval_id;
        token_owner.next_approval_id += 1;
        self.tokens_by_id.insert(&token_id, &token_owner);

        let mut approved = self.approvals.get(&token_id).unwrap_or_default();
        approved.insert(account_id.clone(), approval_id);
        self.approvals.insert(&token_id, &approved);

        // If msg is provided, call nft_on_approve on the approved account
        msg.map(|m| {
            Promise::new(account_id).function_call(
                "nft_on_approve".to_string(),
                serde_json::to_vec(&serde_json::json!({
                    "token_id": token_id,
                    "owner_id": token_owner.owner_id,
                    "approval_id": approval_id,
                    "msg": m,
                }))
                .unwrap(),
                NearToken::from_near(0),
                Gas::from_tgas(10),
            )
        })
    }

    /// Revoke approval for a specific account on a specific token.
    #[payable]
    pub fn nft_revoke(&mut self, token_id: TokenId, account_id: AccountId) {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR"
        );

        let token_owner = self
            .tokens_by_id
            .get(&token_id)
            .unwrap_or_else(|| env::panic_str("Token not found"));

        require!(
            env::predecessor_account_id() == token_owner.owner_id,
            "Only the token owner can revoke"
        );

        let mut approved = self.approvals.get(&token_id).unwrap_or_default();
        approved.remove(&account_id);
        self.approvals.insert(&token_id, &approved);
    }

    /// Revoke all approvals for a specific token.
    #[payable]
    pub fn nft_revoke_all(&mut self, token_id: TokenId) {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR"
        );

        let token_owner = self
            .tokens_by_id
            .get(&token_id)
            .unwrap_or_else(|| env::panic_str("Token not found"));

        require!(
            env::predecessor_account_id() == token_owner.owner_id,
            "Only the token owner can revoke"
        );

        self.approvals.insert(&token_id, &HashMap::new());
    }

    /// View: Check if an account is approved for a token.
    pub fn nft_is_approved(
        &self,
        token_id: TokenId,
        approved_account_id: AccountId,
        approval_id: Option<u64>,
    ) -> bool {
        let approved = match self.approvals.get(&token_id) {
            Some(a) => a,
            None => return false,
        };

        match approved.get(&approved_account_id) {
            Some(&stored_id) => match approval_id {
                Some(expected_id) => stored_id == expected_id,
                None => true,
            },
            None => false,
        }
    }

    // -------------------------------------------------------------------------
    // NEP-181: Enumeration
    // -------------------------------------------------------------------------

    /// View: Total number of NFTs in the contract.
    pub fn nft_total_supply(&self) -> U128 {
        U128::from(self.tokens_by_id.len() as u128)
    }

    /// View: Paginated list of all tokens.
    pub fn nft_tokens(&self, from_index: Option<U128>, limit: Option<u64>) -> Vec<Token> {
        let start: u64 = from_index.map(|i| i.0 as u64).unwrap_or(0);
        let limit = limit.unwrap_or(50).min(100);

        self.tokens_by_id
            .iter()
            .skip(start as usize)
            .take(limit as usize)
            .map(|(token_id, token_owner)| {
                let metadata = self.token_metadata_by_id.get(&token_id);
                let approved = self.approvals.get(&token_id);
                Token {
                    token_id,
                    owner_id: token_owner.owner_id,
                    metadata,
                    approved_account_ids: approved,
                }
            })
            .collect()
    }

    /// View: Number of tokens owned by an account.
    pub fn nft_supply_for_owner(&self, account_id: AccountId) -> U128 {
        let tokens = self.tokens_per_owner.get(&account_id);
        U128::from(tokens.map(|t| t.len() as u128).unwrap_or(0))
    }

    /// View: Paginated list of tokens owned by an account.
    pub fn nft_tokens_for_owner(
        &self,
        account_id: AccountId,
        from_index: Option<U128>,
        limit: Option<u64>,
    ) -> Vec<Token> {
        let token_set = match self.tokens_per_owner.get(&account_id) {
            Some(set) => set,
            None => return vec![],
        };

        let start: u64 = from_index.map(|i| i.0 as u64).unwrap_or(0);
        let limit = limit.unwrap_or(50).min(100);

        token_set
            .iter()
            .skip(start as usize)
            .take(limit as usize)
            .filter_map(|token_id| self.nft_token(token_id))
            .collect()
    }

    // -------------------------------------------------------------------------
    // Admin
    // -------------------------------------------------------------------------

    /// View: Get the contract owner.
    pub fn get_owner(&self) -> AccountId {
        self.owner_id.clone()
    }

    // -------------------------------------------------------------------------
    // Internal / Private Methods
    // -------------------------------------------------------------------------

    /// Callback for nft_transfer_call. Returns true if the token should be
    /// returned to the sender (i.e., the receiver rejected it).
    #[private]
    pub fn nft_resolve_transfer(
        &mut self,
        sender_id: AccountId,
        receiver_id: AccountId,
        token_id: TokenId,
    ) -> bool {
        let should_revert = match env::promise_result(0) {
            PromiseResult::Successful(value) => {
                // If receiver returns true, it means "return the token"
                serde_json::from_slice::<bool>(&value).unwrap_or(true)
            }
            PromiseResult::Failed => true,
        };

        if should_revert {
            // Check the token is still owned by receiver (hasn't been transferred again)
            if let Some(token_owner) = self.tokens_by_id.get(&token_id) {
                if token_owner.owner_id == receiver_id {
                    self.internal_transfer_unchecked(&receiver_id, &sender_id, &token_id);
                    return true; // Token was returned
                }
            }
        }

        false // Token stays with receiver
    }

    /// Internal: transfer a token with authorization checks.
    fn internal_transfer(
        &mut self,
        sender_id: &AccountId,
        receiver_id: &AccountId,
        token_id: &TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
    ) {
        let token_owner = self
            .tokens_by_id
            .get(token_id)
            .unwrap_or_else(|| env::panic_str("Token not found"));

        // Check authorization: must be owner or approved
        if sender_id != &token_owner.owner_id {
            let approved = self.approvals.get(token_id).unwrap_or_default();
            match approved.get(sender_id) {
                Some(&stored_id) => {
                    if let Some(expected_id) = approval_id {
                        require!(stored_id == expected_id, "Approval ID mismatch");
                    }
                }
                None => env::panic_str("Sender is not authorized to transfer this token"),
            }
        }

        require!(
            &token_owner.owner_id != receiver_id,
            "Cannot transfer token to its current owner"
        );

        self.internal_transfer_unchecked(&token_owner.owner_id, receiver_id, token_id);

        // Clear approvals on transfer
        self.approvals.insert(token_id, &HashMap::new());

        // Emit transfer event
        emit_nft_event("nft_transfer", &[serde_json::json!({
            "old_owner_id": token_owner.owner_id,
            "new_owner_id": receiver_id,
            "token_ids": [token_id],
            "memo": memo,
        })]);
    }

    /// Internal: move a token between owners without authorization checks.
    fn internal_transfer_unchecked(
        &mut self,
        from_id: &AccountId,
        to_id: &AccountId,
        token_id: &TokenId,
    ) {
        // Remove from sender's set
        self.internal_remove_token_from_owner(from_id, token_id);

        // Add to receiver's set
        self.internal_add_token_to_owner(to_id, token_id);

        // Update token owner
        let mut token_owner = self.tokens_by_id.get(token_id).unwrap();
        token_owner.owner_id = to_id.clone();
        self.tokens_by_id.insert(token_id, &token_owner);
    }

    /// Internal: add a token to an owner's set, creating the set if needed.
    fn internal_add_token_to_owner(&mut self, account_id: &AccountId, token_id: &TokenId) {
        let mut token_set = self.tokens_per_owner.get(account_id).unwrap_or_else(|| {
            UnorderedSet::new(StorageKey::TokensPerOwnerInner {
                account_hash: env::sha256(account_id.as_bytes()),
            })
        });
        token_set.insert(token_id);
        self.tokens_per_owner.insert(account_id, &token_set);
    }

    /// Internal: remove a token from an owner's set.
    fn internal_remove_token_from_owner(&mut self, account_id: &AccountId, token_id: &TokenId) {
        let mut token_set = self
            .tokens_per_owner
            .get(account_id)
            .unwrap_or_else(|| env::panic_str("Owner has no tokens"));
        token_set.remove(token_id);
        if token_set.is_empty() {
            self.tokens_per_owner.remove(account_id);
        } else {
            self.tokens_per_owner.insert(account_id, &token_set);
        }
    }

    /// Internal: assert caller is contract owner.
    fn assert_owner(&self) {
        require!(
            env::predecessor_account_id() == self.owner_id,
            "Only the contract owner can call this method"
        );
    }
}

// =============================================================================
// Event Helpers (NEP-297)
// =============================================================================

fn emit_nft_event(event: &str, data: &[serde_json::Value]) {
    let log = serde_json::json!({
        "standard": "nep171",
        "version": "1.0.0",
        "event": event,
        "data": data,
    });
    env::log_str(&format!("EVENT_JSON:{}", log));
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

    fn get_context(predecessor: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder.predecessor_account_id(predecessor);
        builder.current_account_id("nft.near".parse().unwrap());
        builder
    }

    fn create_contract() -> Contract {
        let context = get_context(owner());
        testing_env!(context.build());

        Contract::new(
            owner(),
            "My NFT Collection".to_string(),
            "MNFT".to_string(),
            None,
            None,
        )
    }

    fn mint_token(contract: &mut Contract, token_id: &str, receiver: AccountId) {
        let mut context = get_context(owner());
        context.attached_deposit(NearToken::from_yoctonear(MINT_STORAGE_COST));
        testing_env!(context.build());

        contract.nft_mint(
            token_id.to_string(),
            receiver,
            TokenMetadata {
                title: Some(format!("Token #{}", token_id)),
                description: Some("A test token".to_string()),
                media: None,
                media_hash: None,
                copies: Some(1),
                issued_at: None,
                expires_at: None,
                starts_at: None,
                updated_at: None,
                extra: None,
                reference: None,
                reference_hash: None,
            },
        );
    }

    #[test]
    fn test_new() {
        let contract = create_contract();
        let meta = contract.nft_metadata();
        assert_eq!(meta.name, "My NFT Collection");
        assert_eq!(meta.symbol, "MNFT");
        assert_eq!(meta.spec, "nft-2.0.0");
        assert_eq!(contract.nft_total_supply().0, 0);
    }

    #[test]
    fn test_mint() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());

        assert_eq!(contract.nft_total_supply().0, 1);
        assert_eq!(contract.nft_supply_for_owner(alice()).0, 1);

        let token = contract.nft_token("1".to_string()).unwrap();
        assert_eq!(token.owner_id, alice());
        assert_eq!(token.metadata.unwrap().title.unwrap(), "Token #1");
    }

    #[test]
    #[should_panic(expected = "Token ID already exists")]
    fn test_mint_duplicate() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());
        mint_token(&mut contract, "1", bob()); // Should panic
    }

    #[test]
    fn test_transfer() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());

        // Alice transfers to Bob
        let mut context = get_context(alice());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.nft_transfer(bob(), "1".to_string(), None, None);

        let token = contract.nft_token("1".to_string()).unwrap();
        assert_eq!(token.owner_id, bob());
        assert_eq!(contract.nft_supply_for_owner(alice()).0, 0);
        assert_eq!(contract.nft_supply_for_owner(bob()).0, 1);
    }

    #[test]
    fn test_approve_and_transfer() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());

        // Alice approves Bob
        let mut context = get_context(alice());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.nft_approve("1".to_string(), bob(), None);
        assert!(contract.nft_is_approved("1".to_string(), bob(), None));

        // Bob transfers on Alice's behalf
        let mut context = get_context(bob());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.nft_transfer(owner(), "1".to_string(), Some(0), None);

        let token = contract.nft_token("1".to_string()).unwrap();
        assert_eq!(token.owner_id, owner());
    }

    #[test]
    #[should_panic(expected = "Sender is not authorized")]
    fn test_unauthorized_transfer() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());

        // Bob tries to transfer Alice's token without approval
        let mut context = get_context(bob());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.nft_transfer(bob(), "1".to_string(), None, None);
    }

    #[test]
    fn test_enumeration() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());
        mint_token(&mut contract, "2", alice());
        mint_token(&mut contract, "3", bob());

        assert_eq!(contract.nft_total_supply().0, 3);
        assert_eq!(contract.nft_supply_for_owner(alice()).0, 2);
        assert_eq!(contract.nft_supply_for_owner(bob()).0, 1);

        let alice_tokens = contract.nft_tokens_for_owner(alice(), None, None);
        assert_eq!(alice_tokens.len(), 2);

        let all_tokens = contract.nft_tokens(None, Some(2));
        assert_eq!(all_tokens.len(), 2);
    }

    #[test]
    fn test_revoke_approval() {
        let mut contract = create_contract();
        mint_token(&mut contract, "1", alice());

        // Approve Bob
        let mut context = get_context(alice());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());
        contract.nft_approve("1".to_string(), bob(), None);
        assert!(contract.nft_is_approved("1".to_string(), bob(), None));

        // Revoke Bob
        contract.nft_revoke("1".to_string(), bob());
        assert!(!contract.nft_is_approved("1".to_string(), bob(), None));
    }
}
