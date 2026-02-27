// =============================================================================
// NEP-141 Fungible Token — Complete Template
// =============================================================================
// Implements: NEP-141 (Core), NEP-145 (Storage Management), NEP-148 (Metadata)
//
// This is a production-ready fungible token contract using near-sdk v5.x.
// Replace "MyToken" / "MYT" with your token name and symbol.
// =============================================================================

use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::LookupMap;
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{
    env, near, require, AccountId, Balance, BorshStorageKey, Gas, NearToken, PanicOnDefault,
    Promise, PromiseOrValue, PromiseResult,
};

// =============================================================================
// Constants
// =============================================================================

/// Storage cost per account registration (covers LookupMap entry overhead).
const STORAGE_PRICE_PER_BYTE: Balance = 10_000_000_000_000_000_000; // 10^19 yoctoNEAR
const STORAGE_ACCOUNT_COST: Balance = 125 * STORAGE_PRICE_PER_BYTE; // ~0.00125 NEAR

/// Gas reserved for ft_resolve_transfer callback.
const GAS_FOR_RESOLVE_TRANSFER: Gas = Gas::from_tgas(5);
/// Gas reserved for ft_on_transfer on the receiver contract.
const GAS_FOR_FT_ON_TRANSFER: Gas = Gas::from_tgas(10);

// =============================================================================
// Storage Keys
// =============================================================================

/// Unique storage prefixes for each collection, preventing key collisions.
#[derive(BorshStorageKey, BorshSerialize)]
#[borsh(crate = "near_sdk::borsh")]
pub enum StorageKey {
    Accounts,
    StorageDeposits,
}

// =============================================================================
// Metadata (NEP-148)
// =============================================================================

/// Fungible token metadata following the NEP-148 standard.
#[near(serializers = [json, borsh])]
#[derive(Clone)]
pub struct FungibleTokenMetadata {
    pub spec: String,
    pub name: String,
    pub symbol: String,
    pub icon: Option<String>,
    pub reference: Option<String>,
    pub reference_hash: Option<Vec<u8>>,
    pub decimals: u8,
}

// =============================================================================
// Storage Balance Types (NEP-145)
// =============================================================================

#[near(serializers = [json])]
pub struct StorageBalance {
    pub total: U128,
    pub available: U128,
}

#[near(serializers = [json])]
pub struct StorageBalanceBounds {
    pub min: U128,
    pub max: Option<U128>,
}

// =============================================================================
// Contract State
// =============================================================================

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct Contract {
    /// Contract owner who receives the initial token supply.
    owner_id: AccountId,

    /// Token balances per account.
    accounts: LookupMap<AccountId, Balance>,

    /// Total supply of the token (in smallest unit).
    total_supply: Balance,

    /// Token metadata (NEP-148).
    metadata: FungibleTokenMetadata,

    /// Tracks storage deposits per account (NEP-145).
    storage_deposits: LookupMap<AccountId, Balance>,
}

// =============================================================================
// Core Implementation
// =============================================================================

#[near]
impl Contract {
    // -------------------------------------------------------------------------
    // Initialization
    // -------------------------------------------------------------------------

    /// Initialize the contract with token metadata and total supply.
    /// The entire supply is minted to the owner account.
    #[init]
    pub fn new(
        owner_id: AccountId,
        name: String,
        symbol: String,
        icon: Option<String>,
        decimals: u8,
        total_supply: U128,
    ) -> Self {
        require!(!env::state_exists(), "Contract is already initialized");

        let metadata = FungibleTokenMetadata {
            spec: "ft-1.0.0".to_string(),
            name,
            symbol,
            icon,
            reference: None,
            reference_hash: None,
            decimals,
        };

        let mut accounts = LookupMap::new(StorageKey::Accounts);

        // Mint total supply to the owner
        let total: Balance = total_supply.into();
        accounts.insert(&owner_id, &total);

        // Log the mint event (NEP-297)
        emit_ft_event("ft_mint", &[serde_json::json!({
            "owner_id": owner_id,
            "amount": total_supply,
            "memo": "Initial token mint"
        })]);

        Self {
            owner_id,
            accounts,
            total_supply: total,
            metadata,
            storage_deposits: LookupMap::new(StorageKey::StorageDeposits),
        }
    }

    // -------------------------------------------------------------------------
    // NEP-141: Core Fungible Token
    // -------------------------------------------------------------------------

    /// Transfer tokens to a receiver. Requires exactly 1 yoctoNEAR attached
    /// for security (prevents accidental calls).
    #[payable]
    pub fn ft_transfer(&mut self, receiver_id: AccountId, amount: U128, memo: Option<String>) {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR attached"
        );

        let sender_id = env::predecessor_account_id();
        let amount: Balance = amount.into();
        require!(amount > 0, "Transfer amount must be positive");

        self.internal_transfer(&sender_id, &receiver_id, amount, memo);
    }

    /// Transfer tokens to a receiver and call `ft_on_transfer` on the receiver
    /// contract. Returns the number of unused tokens (refunded to sender).
    #[payable]
    pub fn ft_transfer_call(
        &mut self,
        receiver_id: AccountId,
        amount: U128,
        memo: Option<String>,
        msg: String,
    ) -> PromiseOrValue<U128> {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR attached"
        );

        let sender_id = env::predecessor_account_id();
        let amount: Balance = amount.into();
        require!(amount > 0, "Transfer amount must be positive");

        self.internal_transfer(&sender_id, &receiver_id, amount, memo);

        // Call ft_on_transfer on the receiver, then handle the result
        PromiseOrValue::Promise(
            Promise::new(receiver_id.clone())
                .function_call(
                    "ft_on_transfer".to_string(),
                    serde_json::to_vec(&serde_json::json!({
                        "sender_id": sender_id,
                        "amount": U128::from(amount),
                        "msg": msg,
                    }))
                    .unwrap(),
                    NearToken::from_near(0),
                    GAS_FOR_FT_ON_TRANSFER,
                )
                .then(
                    Self::ext(env::current_account_id())
                        .with_static_gas(GAS_FOR_RESOLVE_TRANSFER)
                        .ft_resolve_transfer(sender_id, receiver_id, U128::from(amount)),
                ),
        )
    }

    /// View: Get total token supply.
    pub fn ft_total_supply(&self) -> U128 {
        U128::from(self.total_supply)
    }

    /// View: Get the token balance of a specific account.
    pub fn ft_balance_of(&self, account_id: AccountId) -> U128 {
        U128::from(self.accounts.get(&account_id).unwrap_or(0))
    }

    // -------------------------------------------------------------------------
    // NEP-145: Storage Management
    // -------------------------------------------------------------------------

    /// Register an account for token storage. Must attach enough NEAR to cover
    /// the storage cost. Excess deposit is refunded.
    #[payable]
    pub fn storage_deposit(
        &mut self,
        account_id: Option<AccountId>,
        registration_only: Option<bool>,
    ) -> StorageBalance {
        let deposit = env::attached_deposit().as_yoctonear();
        let account_id = account_id.unwrap_or_else(env::predecessor_account_id);
        let min_deposit = STORAGE_ACCOUNT_COST;

        if self.storage_deposits.get(&account_id).is_some() {
            // Account already registered, refund deposit
            if deposit > 0 {
                Promise::new(env::predecessor_account_id())
                    .transfer(NearToken::from_yoctonear(deposit));
            }
        } else {
            require!(
                deposit >= min_deposit,
                format!(
                    "Minimum deposit is {} yoctoNEAR for storage",
                    min_deposit
                )
            );

            self.storage_deposits.insert(&account_id, &min_deposit);

            // Initialize account balance to 0 if not already present
            if self.accounts.get(&account_id).is_none() {
                self.accounts.insert(&account_id, &0u128);
            }

            // Refund excess
            let refund = deposit - min_deposit;
            if refund > 0 {
                Promise::new(env::predecessor_account_id())
                    .transfer(NearToken::from_yoctonear(refund));
            }
        }

        StorageBalance {
            total: U128::from(min_deposit),
            available: U128::from(0),
        }
    }

    /// Withdraw available storage deposit. For FT, all storage is required,
    /// so available is always 0.
    #[payable]
    pub fn storage_withdraw(&mut self, amount: Option<NearToken>) -> StorageBalance {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR"
        );

        let account_id = env::predecessor_account_id();
        let deposit = self
            .storage_deposits
            .get(&account_id)
            .unwrap_or_else(|| env::panic_str("Account is not registered"));

        if let Some(amt) = amount {
            require!(
                amt.as_yoctonear() == 0,
                "No available storage balance to withdraw"
            );
        }

        StorageBalance {
            total: U128::from(deposit),
            available: U128::from(0),
        }
    }

    /// Unregister the calling account and reclaim storage deposit.
    /// Only succeeds if the account has zero token balance (or force=true).
    #[payable]
    pub fn storage_unregister(&mut self, force: Option<bool>) -> bool {
        require!(
            env::attached_deposit() == NearToken::from_yoctonear(1),
            "Requires exactly 1 yoctoNEAR"
        );

        let account_id = env::predecessor_account_id();
        let deposit = match self.storage_deposits.get(&account_id) {
            Some(d) => d,
            None => return false,
        };

        let balance = self.accounts.get(&account_id).unwrap_or(0);

        if balance > 0 {
            if force.unwrap_or(false) {
                // Burn remaining tokens
                self.total_supply -= balance;
                self.accounts.remove(&account_id);

                emit_ft_event("ft_burn", &[serde_json::json!({
                    "owner_id": account_id,
                    "amount": U128::from(balance),
                    "memo": "Storage unregister with force"
                })]);
            } else {
                env::panic_str(
                    "Account has positive balance. Use force=true to burn and unregister.",
                );
            }
        } else {
            self.accounts.remove(&account_id);
        }

        self.storage_deposits.remove(&account_id);

        // Refund storage deposit
        Promise::new(account_id).transfer(NearToken::from_yoctonear(deposit));

        true
    }

    /// View: Get storage balance bounds.
    pub fn storage_balance_bounds(&self) -> StorageBalanceBounds {
        StorageBalanceBounds {
            min: U128::from(STORAGE_ACCOUNT_COST),
            max: Some(U128::from(STORAGE_ACCOUNT_COST)),
        }
    }

    /// View: Get storage balance for an account.
    pub fn storage_balance_of(&self, account_id: AccountId) -> Option<StorageBalance> {
        self.storage_deposits.get(&account_id).map(|deposit| StorageBalance {
            total: U128::from(deposit),
            available: U128::from(0),
        })
    }

    // -------------------------------------------------------------------------
    // NEP-148: Metadata
    // -------------------------------------------------------------------------

    /// View: Get token metadata.
    pub fn ft_metadata(&self) -> FungibleTokenMetadata {
        self.metadata.clone()
    }

    // -------------------------------------------------------------------------
    // Admin Methods
    // -------------------------------------------------------------------------

    /// View: Get the contract owner.
    pub fn get_owner(&self) -> AccountId {
        self.owner_id.clone()
    }

    /// Transfer ownership to a new account. Only callable by current owner.
    pub fn set_owner(&mut self, new_owner_id: AccountId) {
        self.assert_owner();
        self.owner_id = new_owner_id;
    }

    // -------------------------------------------------------------------------
    // Internal / Private Methods
    // -------------------------------------------------------------------------

    /// Callback for ft_transfer_call. Refunds unused tokens to the sender.
    #[private]
    pub fn ft_resolve_transfer(
        &mut self,
        sender_id: AccountId,
        receiver_id: AccountId,
        amount: U128,
    ) -> U128 {
        let amount: Balance = amount.into();

        let unused = match env::promise_result(0) {
            PromiseResult::Successful(value) => {
                if let Ok(unused_amount) = serde_json::from_slice::<U128>(&value) {
                    std::cmp::min(unused_amount.0, amount)
                } else {
                    amount // If we can't parse, refund everything
                }
            }
            PromiseResult::Failed => amount, // Refund on failure
        };

        if unused > 0 {
            let receiver_balance = self.accounts.get(&receiver_id).unwrap_or(0);
            let refund = std::cmp::min(unused, receiver_balance);

            if refund > 0 {
                // Refund tokens to sender
                let new_receiver_balance = receiver_balance - refund;
                self.accounts.insert(&receiver_id, &new_receiver_balance);

                let sender_balance = self.accounts.get(&sender_id).unwrap_or(0);
                self.accounts.insert(&sender_id, &(sender_balance + refund));

                env::log_str(&format!(
                    "Refund {} tokens from {} to {}",
                    refund, receiver_id, sender_id
                ));
            }

            U128::from(amount - refund)
        } else {
            U128::from(amount) // All tokens were used
        }
    }

    /// Internal: transfer tokens between accounts.
    fn internal_transfer(
        &mut self,
        sender_id: &AccountId,
        receiver_id: &AccountId,
        amount: Balance,
        memo: Option<String>,
    ) {
        require!(sender_id != receiver_id, "Sender and receiver must differ");

        let sender_balance = self
            .accounts
            .get(sender_id)
            .unwrap_or_else(|| env::panic_str("Sender account is not registered"));
        require!(
            sender_balance >= amount,
            format!(
                "Insufficient balance. Have {}, need {}",
                sender_balance, amount
            )
        );

        // Verify receiver is registered
        require!(
            self.accounts.get(receiver_id).is_some(),
            "Receiver account is not registered. Call storage_deposit first."
        );

        // Update balances
        self.accounts.insert(sender_id, &(sender_balance - amount));
        let receiver_balance = self.accounts.get(receiver_id).unwrap_or(0);
        self.accounts
            .insert(receiver_id, &(receiver_balance + amount));

        // Log transfer event (NEP-297)
        emit_ft_event("ft_transfer", &[serde_json::json!({
            "old_owner_id": sender_id,
            "new_owner_id": receiver_id,
            "amount": U128::from(amount),
            "memo": memo,
        })]);
    }

    /// Internal: assert the caller is the contract owner.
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

fn emit_ft_event(event: &str, data: &[serde_json::Value]) {
    let log = serde_json::json!({
        "standard": "nep141",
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

    const ONE_NEAR: Balance = 1_000_000_000_000_000_000_000_000;
    const TOTAL_SUPPLY: Balance = 1_000_000_000_000_000_000_000_000_000; // 1 billion with 18 decimals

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
        builder.current_account_id("contract.near".parse().unwrap());
        builder
    }

    fn create_contract() -> Contract {
        let context = get_context(owner());
        testing_env!(context.build());

        Contract::new(
            owner(),
            "MyToken".to_string(),
            "MYT".to_string(),
            None,
            18,
            U128::from(TOTAL_SUPPLY),
        )
    }

    fn register_account(contract: &mut Contract, account_id: AccountId) {
        let mut context = get_context(account_id.clone());
        context.attached_deposit(NearToken::from_yoctonear(STORAGE_ACCOUNT_COST));
        testing_env!(context.build());
        contract.storage_deposit(Some(account_id), None);
    }

    #[test]
    fn test_new() {
        let contract = create_contract();
        assert_eq!(contract.ft_total_supply().0, TOTAL_SUPPLY);
        assert_eq!(contract.ft_balance_of(owner()).0, TOTAL_SUPPLY);
        assert_eq!(contract.ft_balance_of(alice()).0, 0);
        assert_eq!(contract.get_owner(), owner());
    }

    #[test]
    fn test_metadata() {
        let contract = create_contract();
        let meta = contract.ft_metadata();
        assert_eq!(meta.name, "MyToken");
        assert_eq!(meta.symbol, "MYT");
        assert_eq!(meta.decimals, 18);
        assert_eq!(meta.spec, "ft-1.0.0");
    }

    #[test]
    fn test_storage_deposit_and_transfer() {
        let mut contract = create_contract();

        // Register alice
        register_account(&mut contract, alice());
        assert!(contract.storage_balance_of(alice()).is_some());

        // Transfer from owner to alice
        let mut context = get_context(owner());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        let transfer_amount = 1_000_000_000_000_000_000_000u128; // 1000 tokens
        contract.ft_transfer(alice(), U128::from(transfer_amount), None);

        assert_eq!(contract.ft_balance_of(alice()).0, transfer_amount);
        assert_eq!(
            contract.ft_balance_of(owner()).0,
            TOTAL_SUPPLY - transfer_amount
        );
    }

    #[test]
    #[should_panic(expected = "Insufficient balance")]
    fn test_transfer_insufficient_balance() {
        let mut contract = create_contract();
        register_account(&mut contract, alice());

        // Alice tries to transfer tokens she doesn't have
        let mut context = get_context(alice());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.ft_transfer(owner(), U128::from(100u128), None);
    }

    #[test]
    #[should_panic(expected = "Sender and receiver must differ")]
    fn test_transfer_to_self() {
        let mut contract = create_contract();

        let mut context = get_context(owner());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.ft_transfer(owner(), U128::from(100u128), None);
    }

    #[test]
    #[should_panic(expected = "Receiver account is not registered")]
    fn test_transfer_to_unregistered() {
        let mut contract = create_contract();

        let mut context = get_context(owner());
        context.attached_deposit(NearToken::from_yoctonear(1));
        testing_env!(context.build());

        contract.ft_transfer(bob(), U128::from(100u128), None);
    }

    #[test]
    fn test_storage_balance_bounds() {
        let contract = create_contract();
        let bounds = contract.storage_balance_bounds();
        assert_eq!(bounds.min.0, STORAGE_ACCOUNT_COST);
        assert_eq!(bounds.max.unwrap().0, STORAGE_ACCOUNT_COST);
    }

    #[test]
    #[should_panic(expected = "Only the contract owner")]
    fn test_set_owner_unauthorized() {
        let mut contract = create_contract();

        let context = get_context(alice());
        testing_env!(context.build());

        contract.set_owner(alice());
    }
}
