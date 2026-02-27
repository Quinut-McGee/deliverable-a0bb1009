# NEAR Smart Contract Generator — Knowledge Base

## Table of Contents
1. [near-sdk-rs v5.x API Reference](#near-sdk-rs-v5x-api-reference)
2. [Storage Types Comparison](#storage-types-comparison)
3. [NEP Standards Overview](#nep-standards-overview)
4. [Common Patterns](#common-patterns)
5. [Gas and Storage Costs](#gas-and-storage-costs)
6. [Cargo.toml Template](#cargotoml-template)
7. [Testing Patterns](#testing-patterns)
8. [NEAR CLI Reference](#near-cli-reference)

---

## near-sdk-rs v5.x API Reference

### Key Macros

#### `#[near(contract_state)]`
Applied to the main contract struct. Replaces the deprecated `#[near_bindgen]`. Automatically derives BorshSerialize and BorshDeserialize.

```rust
#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct Contract {
    owner_id: AccountId,
    data: LookupMap<AccountId, String>,
}
```

#### `#[near]`
Applied to `impl` blocks to expose methods as contract endpoints. Replaces `#[near_bindgen]` on impl blocks.

```rust
#[near]
impl Contract {
    #[init]
    pub fn new(owner_id: AccountId) -> Self { ... }

    pub fn get_data(&self, account_id: AccountId) -> Option<String> { ... }

    pub fn set_data(&mut self, value: String) { ... }
}
```

#### `#[near(serializers = [json, borsh])]`
Applied to non-contract structs that need serialization. Generates both JSON (for external APIs) and Borsh (for storage) serialization.

```rust
#[near(serializers = [json, borsh])]
#[derive(Clone)]
pub struct TokenMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub media: Option<String>,
}
```

#### `#[near(serializers = [borsh])]`
For structs that only need Borsh serialization (e.g., storage key enums).

```rust
#[near(serializers = [borsh])]
pub enum StorageKey {
    Accounts,
    Balances,
    Metadata,
}
```

#### Method Annotations
| Annotation | Purpose |
|-----------|---------|
| `#[init]` | Constructor, called once on deployment |
| `#[payable]` | Method accepts attached NEAR deposit |
| `#[private]` | Only callable by the contract itself (for callbacks) |
| `#[handle_result]` | Method returns `Result<T, E>` instead of panicking |

### Key Types

| Type | Import | Description |
|------|--------|-------------|
| `AccountId` | `near_sdk::AccountId` | Validated NEAR account identifier |
| `Balance` | `near_sdk::Balance` | Alias for `u128`, denominated in yoctoNEAR |
| `Gas` | `near_sdk::Gas` | Gas amount, construct with `Gas::from_tgas(5)` |
| `NearToken` | `near_sdk::NearToken` | Token amount, construct with `NearToken::from_near(1)` |
| `Promise` | `near_sdk::Promise` | Cross-contract call builder |
| `PromiseOrValue<T>` | `near_sdk::PromiseOrValue` | Return type for methods that may do cross-contract calls |
| `BorshStorageKey` | `near_sdk::BorshStorageKey` | Derive macro for storage key enums |

### `env` Functions

| Function | Returns | Description |
|----------|---------|-------------|
| `env::predecessor_account_id()` | `AccountId` | Account that called this method |
| `env::current_account_id()` | `AccountId` | This contract's account |
| `env::signer_account_id()` | `AccountId` | Transaction signer (use with caution) |
| `env::attached_deposit()` | `NearToken` | NEAR attached to this call |
| `env::prepaid_gas()` | `Gas` | Total gas budget for this call |
| `env::used_gas()` | `Gas` | Gas consumed so far |
| `env::block_timestamp()` | `u64` | Current block timestamp in nanoseconds |
| `env::block_height()` | `u64` | Current block height |
| `env::storage_usage()` | `u64` | Current storage used in bytes |
| `env::account_balance()` | `NearToken` | Contract's NEAR balance |
| `env::panic_str(msg)` | `!` | Panic with a message |
| `env::log_str(msg)` | `()` | Log a message to transaction receipt |
| `env::sha256(data)` | `Vec<u8>` | SHA-256 hash |
| `env::keccak256(data)` | `Vec<u8>` | Keccak-256 hash |
| `env::random_seed()` | `Vec<u8>` | Pseudorandom bytes from block VRF |

### Promise API (Cross-Contract Calls)

```rust
// Simple cross-contract call
Promise::new(receiver_id)
    .function_call(
        "method_name".to_string(),
        serde_json::to_vec(&args).unwrap(),
        NearToken::from_near(0),  // attached deposit
        Gas::from_tgas(5),        // gas
    );

// With callback
Promise::new(receiver_id)
    .function_call(...)
    .then(
        Self::ext(env::current_account_id())
            .with_static_gas(Gas::from_tgas(5))
            .on_callback()
    );
```

---

## Storage Types Comparison

### Overview

| Type | Iteration | Ordered | Gas (read) | Gas (write) | Use Case |
|------|-----------|---------|------------|-------------|----------|
| `LookupMap<K, V>` | No | No | Low | Low | Simple key-value, most common |
| `UnorderedMap<K, V>` | Yes | No | Low | Medium | Key-value when you need `.iter()` or `.len()` |
| `TreeMap<K, V>` | Yes | Yes | Medium | Medium | Sorted keys, range queries |
| `LookupSet<K>` | No | No | Low | Low | Membership checks only |
| `UnorderedSet<K>` | Yes | No | Low | Medium | Set with enumeration |
| `Vector<T>` | Yes | N/A | Low | Low | Ordered list by index |
| `LazyOption<T>` | N/A | N/A | Low | Low | Single large optional value |

### Initialization

All collections require a unique storage prefix. Use an enum for type safety:

```rust
#[near(serializers = [borsh])]
pub enum StorageKey {
    Balances,
    Allowances,
    AccountTokens,
    TokenMetadata,
    AccountTokensInner { account_hash: Vec<u8> },
}

// Usage
let balances: LookupMap<AccountId, u128> = LookupMap::new(StorageKey::Balances);
```

### Nested Collections

For per-account collections (e.g., each account has a set of token IDs):

```rust
// In contract state
tokens_per_owner: LookupMap<AccountId, UnorderedSet<TokenId>>,

// When creating inner set, use unique prefix per account
let inner_key = StorageKey::AccountTokensInner {
    account_hash: env::sha256(account_id.as_bytes()),
};
let token_set = UnorderedSet::new(inner_key);
```

---

## NEP Standards Overview

### NEP-141: Fungible Token Core

The base standard for fungible tokens on NEAR.

**Required Methods:**
```rust
// Transfer tokens to a receiver
fn ft_transfer(&mut self, receiver_id: AccountId, amount: U128, memo: Option<String>);

// Transfer tokens and call a method on the receiver
fn ft_transfer_call(&mut self, receiver_id: AccountId, amount: U128, memo: Option<String>, msg: String) -> PromiseOrValue<U128>;

// View: total token supply
fn ft_total_supply(&self) -> U128;

// View: balance of an account
fn ft_balance_of(&self, account_id: AccountId) -> U128;
```

**Required Events:**
```rust
// Emit on transfer
FtTransfer { old_owner_id, new_owner_id, amount, memo }

// Emit on mint
FtMint { owner_id, amount, memo }

// Emit on burn
FtBurn { owner_id, amount, memo }
```

### NEP-145: Storage Management

Manages storage staking for accounts that interact with the contract.

**Required Methods:**
```rust
#[payable]
fn storage_deposit(&mut self, account_id: Option<AccountId>, registration_only: Option<bool>) -> StorageBalance;

#[payable]
fn storage_withdraw(&mut self, amount: Option<NearToken>) -> StorageBalance;

#[payable]
fn storage_unregister(&mut self, force: Option<bool>) -> bool;

fn storage_balance_bounds(&self) -> StorageBalanceBounds;

fn storage_balance_of(&self, account_id: AccountId) -> Option<StorageBalance>;
```

### NEP-148: Fungible Token Metadata

**Required struct:**
```rust
pub struct FungibleTokenMetadata {
    pub spec: String,           // "ft-1.0.0"
    pub name: String,           // "My Token"
    pub symbol: String,         // "MYT"
    pub icon: Option<String>,   // SVG or data URI
    pub reference: Option<String>,
    pub reference_hash: Option<Base64VecU8>,
    pub decimals: u8,           // typically 18 or 24
}
```

### NEP-171: NFT Core

**Required Methods:**
```rust
#[payable]
fn nft_transfer(&mut self, receiver_id: AccountId, token_id: TokenId, approval_id: Option<u64>, memo: Option<String>);

#[payable]
fn nft_transfer_call(&mut self, receiver_id: AccountId, token_id: TokenId, approval_id: Option<u64>, memo: Option<String>, msg: String) -> PromiseOrValue<bool>;

fn nft_token(&self, token_id: TokenId) -> Option<Token>;
```

### NEP-177: NFT Metadata

**Contract-level metadata:**
```rust
pub struct NFTContractMetadata {
    pub spec: String,              // "nft-2.0.0"
    pub name: String,
    pub symbol: String,
    pub icon: Option<String>,
    pub base_uri: Option<String>,
    pub reference: Option<String>,
    pub reference_hash: Option<Base64VecU8>,
}
```

**Token-level metadata:**
```rust
pub struct TokenMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub media: Option<String>,
    pub media_hash: Option<Base64VecU8>,
    pub copies: Option<u64>,
    pub issued_at: Option<String>,
    pub expires_at: Option<String>,
    pub starts_at: Option<String>,
    pub updated_at: Option<String>,
    pub extra: Option<String>,
    pub reference: Option<String>,
    pub reference_hash: Option<Base64VecU8>,
}
```

### NEP-178: NFT Approval Management

```rust
#[payable]
fn nft_approve(&mut self, token_id: TokenId, account_id: AccountId, msg: Option<String>) -> Option<Promise>;

#[payable]
fn nft_revoke(&mut self, token_id: TokenId, account_id: AccountId);

#[payable]
fn nft_revoke_all(&mut self, token_id: TokenId);

fn nft_is_approved(&self, token_id: TokenId, approved_account_id: AccountId, approval_id: Option<u64>) -> bool;
```

### NEP-181: NFT Enumeration

```rust
fn nft_total_supply(&self) -> U128;
fn nft_tokens(&self, from_index: Option<U128>, limit: Option<u64>) -> Vec<Token>;
fn nft_supply_for_owner(&self, account_id: AccountId) -> U128;
fn nft_tokens_for_owner(&self, account_id: AccountId, from_index: Option<U128>, limit: Option<u64>) -> Vec<Token>;
```

### NEP-199: NFT Royalties / Payouts

```rust
fn nft_payout(&self, token_id: TokenId, balance: U128, max_len_payout: u32) -> Payout;

#[payable]
fn nft_transfer_payout(&mut self, receiver_id: AccountId, token_id: TokenId, approval_id: Option<u64>, memo: Option<String>, balance: U128, max_len_payout: u32) -> Payout;
```

---

## Common Patterns

### Owner-Only Access

```rust
#[near(contract_state)]
pub struct Contract {
    owner_id: AccountId,
}

#[near]
impl Contract {
    fn assert_owner(&self) {
        require!(
            env::predecessor_account_id() == self.owner_id,
            "Only the contract owner can call this method"
        );
    }

    pub fn set_owner(&mut self, new_owner_id: AccountId) {
        self.assert_owner();
        self.owner_id = new_owner_id;
    }
}
```

### Storage Management Pattern

```rust
fn measure_storage_cost<F: FnOnce(&mut Self)>(&mut self, action: F) -> u128 {
    let initial_storage = env::storage_usage();
    action(self);
    let final_storage = env::storage_usage();
    let storage_used = final_storage.saturating_sub(initial_storage);
    storage_used as u128 * env::storage_byte_cost().as_yoctonear()
}
```

### Cross-Contract Calls with Callbacks

```rust
#[near]
impl Contract {
    pub fn do_cross_contract_call(&mut self, target: AccountId) -> Promise {
        Promise::new(target)
            .function_call(
                "external_method".to_string(),
                b"{}".to_vec(),
                NearToken::from_near(0),
                Gas::from_tgas(10),
            )
            .then(
                Self::ext(env::current_account_id())
                    .with_static_gas(Gas::from_tgas(5))
                    .on_external_call_complete()
            )
    }

    #[private]
    pub fn on_external_call_complete(&mut self) {
        match env::promise_result(0) {
            PromiseResult::Successful(value) => {
                // Handle success
                let result: String = serde_json::from_slice(&value).unwrap();
                env::log_str(&format!("Call succeeded: {}", result));
            }
            PromiseResult::Failed => {
                // Handle failure — refund, revert state, etc.
                env::log_str("Cross-contract call failed");
            }
        }
    }
}
```

### Pagination Pattern

```rust
pub fn get_items(&self, from_index: Option<u64>, limit: Option<u64>) -> Vec<Item> {
    let start = from_index.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(100); // Cap at 100

    self.items.iter()
        .skip(start as usize)
        .take(limit as usize)
        .collect()
}
```

### Storage Key Enum Pattern

```rust
#[near(serializers = [borsh])]
pub enum StorageKey {
    Accounts,
    Balances,
    TokensPerOwner,
    TokensPerOwnerInner { account_hash: Vec<u8> },
    Metadata,
    Approvals,
}
```

### Event Logging (NEP-297)

```rust
use near_sdk::serde_json;

fn emit_event(standard: &str, version: &str, event: &str, data: &[serde_json::Value]) {
    let log = serde_json::json!({
        "standard": standard,
        "version": version,
        "event": event,
        "data": data,
    });
    env::log_str(&format!("EVENT_JSON:{}", log));
}
```

---

## Gas and Storage Costs

### Gas Reference

| Operation | Approximate Gas |
|-----------|----------------|
| Simple view call | ~1 TGas |
| Simple state change | ~5 TGas |
| Storage write (per byte) | ~10 GGas (0.01 TGas) |
| Storage read (per byte) | ~6 GGas |
| Cross-contract call overhead | ~5 TGas |
| SHA-256 hash (32 bytes) | ~3 GGas |
| Promise creation | ~1 TGas |
| `ft_transfer` typical | ~15 TGas |
| `nft_transfer` typical | ~20 TGas |
| Maximum per transaction | 300 TGas |

**Gas Units:**
- 1 TGas = 1,000,000,000,000 gas (10^12)
- 1 PGas = 1,000 TGas (10^15)
- Transaction limit: 300 TGas
- Use `Gas::from_tgas(N)` to construct gas values

### Storage Costs

| Item | Approximate Size | Cost (at 10^19 yoctoNEAR/byte) |
|------|-----------------|------|
| AccountId (typical) | ~30 bytes | ~0.0003 NEAR |
| u128 balance | 16 bytes | ~0.00016 NEAR |
| LookupMap entry overhead | ~40 bytes | ~0.0004 NEAR |
| UnorderedMap entry overhead | ~100 bytes | ~0.001 NEAR |
| Empty contract | ~100 KB | ~1 NEAR |
| Storage cost per byte | 1 byte | 10^19 yoctoNEAR (~0.0001 NEAR) |

**Storage Staking:**
- NEAR uses storage staking: contract must maintain a balance proportional to storage used.
- Cost: 1 NEAR per 100 KB of storage.
- When storage is freed, the staked NEAR becomes available again.

---

## Cargo.toml Template

```toml
[package]
name = "contract-name"
version = "1.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
near-sdk = "5.6.0"

[dev-dependencies]
near-sdk = { version = "5.6.0", features = ["unit-testing"] }

[profile.release]
codegen-units = 1
opt-level = "z"
lto = true
debug = false
panic = "abort"
overflow-checks = true
```

**Additional common dependencies:**

```toml
# For JSON serialization in cross-contract call args
serde_json = "1.0"

# For contract standards (FT, NFT) — if using near-contract-standards
near-contract-standards = "5.6.0"
```

---

## Testing Patterns

### Basic Test Setup

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::VMContextBuilder;
    use near_sdk::testing_env;

    fn get_context(predecessor: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder.predecessor_account_id(predecessor);
        builder
    }

    #[test]
    fn test_initialization() {
        let owner: AccountId = "owner.near".parse().unwrap();
        let context = get_context(owner.clone());
        testing_env!(context.build());

        let contract = Contract::new(owner.clone());
        assert_eq!(contract.get_owner(), owner);
    }
}
```

### Testing with Attached Deposit

```rust
#[test]
fn test_with_deposit() {
    let user: AccountId = "user.near".parse().unwrap();
    let mut context = get_context(user.clone());
    context.attached_deposit(NearToken::from_near(1));
    testing_env!(context.build());

    let mut contract = Contract::new("owner.near".parse().unwrap());
    contract.deposit();
    assert_eq!(contract.get_balance(user), NearToken::from_near(1));
}
```

### Testing Panics

```rust
#[test]
#[should_panic(expected = "Only the contract owner")]
fn test_unauthorized_access() {
    let hacker: AccountId = "hacker.near".parse().unwrap();
    let context = get_context(hacker);
    testing_env!(context.build());

    let mut contract = Contract::new("owner.near".parse().unwrap());
    contract.admin_only_method(); // Should panic
}
```

### Testing with Block Timestamp

```rust
#[test]
fn test_time_dependent() {
    let user: AccountId = "user.near".parse().unwrap();
    let mut context = get_context(user);

    // Set timestamp to a specific value (nanoseconds)
    let start_time = 1_000_000_000_000_000_000; // 1 second in nanos
    context.block_timestamp(start_time);
    testing_env!(context.build());

    let mut contract = Contract::new("owner.near".parse().unwrap());
    contract.create_proposal("Test".to_string());

    // Advance time by 1 day
    context.block_timestamp(start_time + 86_400_000_000_000);
    testing_env!(context.build());

    // Now the proposal voting period has ended
    assert!(contract.is_proposal_expired(0));
}
```

### Testing Storage Changes

```rust
#[test]
fn test_storage_accounting() {
    let user: AccountId = "user.near".parse().unwrap();
    let mut context = get_context(user.clone());
    context.attached_deposit(NearToken::from_near(1));
    testing_env!(context.build());

    let mut contract = Contract::new("owner.near".parse().unwrap());

    let storage_before = env::storage_usage();
    contract.add_data("key".to_string(), "value".to_string());
    let storage_after = env::storage_usage();

    assert!(storage_after > storage_before);
}
```

---

## NEAR CLI Reference

### Build and Deploy

```bash
# Install cargo-near
cargo install cargo-near

# Build the contract
cargo near build

# Deploy (without init)
near contract deploy <account-id> \
  use-file ./target/near/<contract>.wasm \
  without-init-call \
  network-config testnet \
  sign-with-keychain send

# Deploy (with init)
near contract deploy <account-id> \
  use-file ./target/near/<contract>.wasm \
  with-init-call new \
  json-args '{"owner_id": "<owner-account>"}' \
  prepaid-gas '100 Tgas' \
  attached-deposit '0 NEAR' \
  network-config testnet \
  sign-with-keychain send
```

### Call Methods

```bash
# Change method (transaction)
near contract call-function as-transaction <contract-id> \
  <method_name> \
  json-args '{"param": "value"}' \
  prepaid-gas '30 Tgas' \
  attached-deposit '0 NEAR' \
  sign-with-keychain send

# View method (no transaction)
near contract call-function as-read-only <contract-id> \
  <method_name> \
  json-args '{"param": "value"}' \
  network-config testnet
```

### Account Management

```bash
# Create testnet account
near account create-account fund-myself <new-account>.testnet '1 NEAR' \
  autogenerate-new-keypair save-to-keychain \
  network-config testnet create

# View account state
near account view-account-summary <account-id> network-config testnet
```
