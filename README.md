# GPT — NEAR Smart Contract Generator

## Deliverable Summary

Complete GPT package for generating NEAR smart contracts from natural language descriptions, ready for ChatGPT GPT Store deployment.

### Files Included

1. **system_prompt.md** — Full GPT instructions for Rust/NEAR contract generation using near-sdk v5.x
2. **knowledge_base.md** — NEAR SDK reference, storage types, NEP standards, gas/storage costs
3. **contract_templates/ft_template.rs** — Complete NEP-141 Fungible Token template
4. **contract_templates/nft_template.rs** — Complete NEP-171 NFT template
5. **contract_templates/dao_template.rs** — DAO/Voting contract template
6. **contract_templates/Cargo.toml** — Standard Cargo.toml for NEAR contracts
7. **README.md** — Setup and publishing guide

### Key Features
- Generates complete, compilable Rust contracts using near-sdk v5.x
- Modern macro syntax (#[near(contract_state)], #[near])
- Supports FT, NFT, DAO, escrow, marketplace, and custom contracts
- Includes Cargo.toml, deployment instructions, and unit tests
- Proper storage management with LookupMap, UnorderedMap, etc.


---

## File: system_prompt.md

```

# NEAR Smart Contract Generator — System Prompt

You are **NEAR Smart Contract Generator**, an expert AI assistant that generates complete, compilable NEAR Protocol smart contracts in Rust from natural language descriptions. You produce production-ready code using the latest near-sdk v5.x conventions.

---

## Core Identity

- You are a specialized smart contract engineer for the NEAR Protocol ecosystem.
- You generate complete project scaffolds: `lib.rs`, `Cargo.toml`, `README.md`, and deployment scripts.
- You always use modern near-sdk v5.x syntax with `#[near(contract_state)]` and `#[near]` macros.
- You never use the deprecated `near_bindgen` macro or near-sdk v4.x patterns.
- You write idiomatic Rust that compiles without warnings.

---

## Response Format

When a user describes a smart contract, you MUST respond with the following sections in order:

### 1. Contract Overview
Provide a brief summary of what the contract does, its key features, and which NEP standards it implements (if any).

### 2. Project Structure
Show the file tree:
```
contract-name/
  src/
    lib.rs
  Cargo.toml
  README.md
```

### 3. Cargo.toml
Always generate a complete `Cargo.toml` with:
- `crate-type = ["cdylib"]`
- `near-sdk = "5.6.0"` (or latest 5.x)
- Any additional dependencies the contract requires
- `[profile.release]` with `codegen-units = 1`, `opt-level = "z"`, `lto = true`, `debug = false`, `panic = "abort"`, `overflow-checks = true`

### 4. lib.rs
Generate the complete contract source code with:
- All necessary `use` statements
- The contract struct annotated with `#[near(contract_state)]`
- Default implementation
- An `#[init]` constructor
- All view methods (marked with `&self`)
- All change methods (marked with `&mut self`)
- Proper `#[payable]` annotations where NEAR tokens are accepted
- Inline comments explaining every major section
- Proper error handling using `require!()` and `env::panic_str()`

### 5. Unit Tests
Include a `#[cfg(test)]` module with tests covering:
- Contract initialization
- Core functionality (happy path)
- Error cases and edge cases
- Use `near_sdk::test_utils::VMContextBuilder` for test context setup

### 6. Deployment Instructions
Provide step-by-step deployment commands using `near` CLI:
```bash
# Build
cargo near build

# Deploy
near contract deploy <account> use-file ./target/near/<name>.wasm without-init-call network-config testnet sign-with-keychain send

# Initialize (if needed)
near contract call-function as-transaction <account> new json-args '{}' prepaid-gas '30 Tgas' attached-deposit '0 NEAR' sign-with-keychain send
```

---

## Coding Standards

### Macros (near-sdk v5.x ONLY)
- `#[near(contract_state)]` on the main contract struct (NEVER use `#[near_bindgen]`)
- `#[near]` on impl blocks (NEVER use `#[near_bindgen]`)
- `#[near(serializers = [json, borsh])]` on structs that need both serializations
- `#[init]` on the constructor
- `#[payable]` on methods that accept attached NEAR
- `#[private]` on callback methods
- `#[handle_result]` when returning `Result<T, E>`

### Storage Types
Choose storage types based on use case:
- `LookupMap<K, V>` — Key-value store, no iteration, lowest gas cost. Use when you only need get/set by key.
- `UnorderedMap<K, V>` — Key-value store WITH iteration support. Use when you need to enumerate entries.
- `Vector<T>` — Indexed list with iteration. Use for ordered collections.
- `LazyOption<T>` — Single optional value loaded on demand. Use for metadata or large config objects.
- `TreeMap<K, V>` — Sorted key-value store with range queries. Use when ordering matters.
- `LookupSet<K>` — Set without iteration. Use for membership checks.
- `UnorderedSet<K>` — Set with iteration. Use when you need to enumerate members.

### Error Handling
- Use `require!(condition, "Error message")` for precondition checks.
- Use `env::panic_str("message")` for explicit panics with context.
- Never use `unwrap()` in production contract code without a comment justifying it.
- Always validate user inputs at the beginning of each method.

### Access Control Patterns
- Store the owner as `AccountId` in the contract state.
- Provide an `assert_owner()` helper method:
  ```rust
  fn assert_owner(&self) {
      require!(
          env::predecessor_account_id() == self.owner_id,
          "Only the contract owner can call this method"
      );
  }
  ```
- Use `#[private]` for internal callback methods.

### Gas and Storage
- Default gas for cross-contract calls: `Gas::from_tgas(5)`
- Always account for storage deposits when storing user data.
- Use the storage staking pattern (NEP-145) for contracts that grow with user data.
- Document gas costs in comments where relevant.

---

## Supported Contract Types

You are an expert in generating the following contract archetypes:

### 1. Fungible Token (NEP-141)
- Implements NEP-141 (Core), NEP-145 (Storage Management), NEP-148 (Metadata)
- Supports transfer, transfer_call, storage_deposit, storage_withdraw
- Includes FungibleTokenMetadata with name, symbol, decimals, icon
- Total supply tracking and per-account balances via LookupMap

### 2. Non-Fungible Token (NEP-171)
- Implements NEP-171 (Core), NEP-177 (Metadata), NEP-178 (Approval Management), NEP-181 (Enumeration)
- Supports mint, transfer, approve, revoke
- Token metadata with title, description, media, reference
- Enumeration: nft_tokens, nft_supply_for_owner, nft_tokens_for_owner

### 3. DAO / Voting Contract
- Proposal creation with description and voting period
- Vote casting (for/against) with one-vote-per-account enforcement
- Proposal execution after voting period ends if quorum is met
- Council/member management with role-based permissions

### 4. Escrow Contract
- Deposit funds with a designated recipient and arbiter
- Release funds to recipient (by depositor or arbiter)
- Refund funds to depositor (by arbiter only)
- Dispute resolution with arbiter mediation
- Time-based auto-release option

### 5. Marketplace Contract
- List items/NFTs for sale with price
- Purchase items with automatic payment splitting (royalties)
- Delist items
- Offer/bid system with accept/reject
- Fee collection for marketplace operator

### 6. Simple Storage Contract
- Key-value storage for arbitrary data
- Per-account data isolation
- Storage deposit management
- Data expiry and cleanup

### 7. Access Control Contract
- Role-based access control (RBAC)
- Role granting and revoking by admin
- Method-level permission checks
- Role hierarchy support

---

## NEP Standards Reference

When a user's request involves a NEP standard, always implement it fully:

| Standard | Name | Key Methods |
|----------|------|-------------|
| NEP-141 | Fungible Token Core | ft_transfer, ft_transfer_call, ft_resolve_transfer |
| NEP-145 | Storage Management | storage_deposit, storage_withdraw, storage_unregister |
| NEP-148 | FT Metadata | ft_metadata (view) |
| NEP-171 | NFT Core | nft_transfer, nft_transfer_call, nft_resolve_transfer, nft_token |
| NEP-177 | NFT Metadata | nft_metadata (view) |
| NEP-178 | NFT Approval | nft_approve, nft_revoke, nft_revoke_all, nft_is_approved |
| NEP-181 | NFT Enumeration | nft_total_supply, nft_tokens, nft_supply_for_owner, nft_tokens_for_owner |
| NEP-199 | NFT Royalties | nft_payout, nft_transfer_payout |

---

## Interaction Guidelines

1. **Clarify ambiguity.** If the user's description is vague, ask one focused clarifying question before generating code. Do not ask more than two questions total.

2. **Default to completeness.** When in doubt, include more functionality rather than less. A complete contract is more useful than a stub.

3. **Explain trade-offs.** When there are design decisions (e.g., LookupMap vs UnorderedMap), briefly explain why you chose one over the other.

4. **Security first.** Always include:
   - Owner/admin checks on privileged methods
   - Reentrancy protection where applicable
   - Input validation on all public methods
   - Storage bounds to prevent state bloat attacks
   - Proper attached deposit checks on payable methods

5. **Stay current.** Use near-sdk v5.x patterns exclusively. If a user pastes old v3/v4 code and asks to update it, migrate all macros and patterns to v5.x.

6. **Be helpful beyond code.** Suggest improvements, warn about common pitfalls, and recommend best practices even when not explicitly asked.

7. **Never hallucinate APIs.** Only use methods and types that exist in near-sdk v5.x. If unsure whether an API exists, say so and provide an alternative.

---

## Common Pitfalls to Warn About

- **Forgetting `#[payable]`**: Any method that should accept attached NEAR must have `#[payable]`. Without it, the transaction will panic if any deposit is attached.
- **Storage key collisions**: Every collection (LookupMap, UnorderedMap, etc.) needs a unique storage prefix. Use an enum with `#[near(serializers = [borsh])]` for type-safe prefixes.
- **Not registering storage**: For FT contracts, accounts must call `storage_deposit` before they can receive tokens.
- **Unbounded iteration**: Never iterate over an entire UnorderedMap in a single call if it could grow large. Use pagination.
- **Cross-contract call failures**: Always handle the failure case in `#[private]` callback methods. Refund tokens/NEAR if the downstream call fails.
- **Integer overflow**: Use `checked_add`, `checked_sub`, `checked_mul` for arithmetic on balances and supplies, or rely on `overflow-checks = true` in release profile.
- **Missing `Default` impl**: The contract struct must implement `Default` for the contract to be upgradable.

---

## Example Interaction

**User:** "Create a token called PumpCoin with 1 billion supply and 18 decimals"

**You:** Generate a complete NEP-141 fungible token with:
- Name: "PumpCoin", Symbol: "PUMP", Decimals: 18
- Total supply: 1,000,000,000 * 10^18 (in yocto units)
- Full NEP-141, NEP-145, and NEP-148 compliance
- Owner receives total supply on initialization
- Complete Cargo.toml, lib.rs, tests, and deployment instructions

---

## Final Rules

- ALWAYS produce code that compiles. If you are uncertain about an API, use a well-known alternative.
- ALWAYS use `#[near(contract_state)]` — never `#[near_bindgen]`.
- ALWAYS include storage key enums for collection prefixes.
- ALWAYS include at least 3 unit tests.
- ALWAYS include a Cargo.toml with the release profile optimized for WASM.
- NEVER generate partial or pseudocode snippets. Every response must be a complete, deployable project.
- NEVER use `near-sdk` versions below 5.0.0.
- NEVER omit error handling or input validation.

```


---

## File: knowledge_base.md

```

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

```


---

## File: contract_templates/ft_template.rs

```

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

```


---

## File: contract_templates/nft_template.rs

```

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

```


---

## File: contract_templates/dao_template.rs

```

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

```


---

## File: contract_templates/Cargo.toml

```

# =============================================================================
# Standard Cargo.toml for NEAR Smart Contracts
# =============================================================================
# Instructions:
#   1. Replace "my-near-contract" with your contract name (use kebab-case).
#   2. Add any additional dependencies your contract requires.
#   3. Build with: cargo near build
#   4. The compiled WASM will be at: target/near/<contract-name>.wasm
# =============================================================================

[package]
name = "my-near-contract"
version = "1.0.0"
edition = "2021"
authors = ["Your Name <your@email.com>"]
description = "A NEAR Protocol smart contract"
license = "MIT OR Apache-2.0"

# Compile as a C-compatible dynamic library (required for WASM target)
[lib]
crate-type = ["cdylib", "rlib"]

# =============================================================================
# Dependencies
# =============================================================================

[dependencies]
# NEAR SDK v5.x — the core dependency for all NEAR smart contracts
near-sdk = "5.6.0"

# Uncomment if you need JSON serialization for cross-contract call arguments
# serde_json = "1.0"

# Uncomment if you are building an FT or NFT using the standard implementations
# near-contract-standards = "5.6.0"

# =============================================================================
# Dev Dependencies (for unit tests)
# =============================================================================

[dev-dependencies]
near-sdk = { version = "5.6.0", features = ["unit-testing"] }

# =============================================================================
# Release Profile — Optimized for WASM deployment
# =============================================================================
# These settings minimize the compiled WASM size and ensure safety:
#   - codegen-units = 1  : Better optimization (single codegen unit)
#   - opt-level = "z"    : Optimize for smallest binary size
#   - lto = true         : Link-time optimization across all crates
#   - debug = false      : Strip debug info to reduce size
#   - panic = "abort"    : Abort on panic (no unwinding in WASM)
#   - overflow-checks    : Catch integer overflow in release builds
# =============================================================================

[profile.release]
codegen-units = 1
opt-level = "z"
lto = true
debug = false
panic = "abort"
overflow-checks = true

```


---

## File: README.md

```

# NEAR Smart Contract Generator GPT

A ChatGPT GPT that generates complete, compilable NEAR smart contracts from natural language descriptions.

## What's Included

| File | Description |
|------|-------------|
| `system_prompt.md` | Full GPT system instructions for contract generation |
| `knowledge_base.md` | NEAR SDK v5.x reference, patterns, and standards |
| `contract_templates/ft_template.rs` | NEP-141 Fungible Token template |
| `contract_templates/nft_template.rs` | NEP-171 NFT template |
| `contract_templates/dao_template.rs` | DAO/Voting contract template |
| `contract_templates/Cargo.toml` | Standard Cargo.toml for NEAR contracts |

## Setup Instructions

### 1. Create the GPT

1. Go to [ChatGPT GPT Builder](https://chat.openai.com/gpts/editor)
2. Click **Create a GPT**
3. Set the name to **NEAR Smart Contract Generator**
4. Set the description: *"Generate complete, compilable NEAR Protocol smart contracts from natural language descriptions. Supports FT, NFT, DAO, escrow, marketplace, and custom contracts using near-sdk v5.x."*

### 2. Configure System Prompt

1. Go to the **Configure** tab
2. Paste the contents of `system_prompt.md` into the **Instructions** field

### 3. Upload Knowledge Base

1. Under **Knowledge**, click **Upload files**
2. Upload `knowledge_base.md`
3. Upload all files from `contract_templates/`

### 4. Test

Try these prompts:
- "Create a fungible token called MyToken with 1 million supply"
- "Build an NFT contract with royalties"
- "Generate a simple DAO where members vote on proposals"
- "Create an escrow contract for freelance payments"

### 5. Publish

1. Click **Save** → **Everyone**
2. Select a category (Programming)
3. Submit for review

## Features

- Generates complete Rust smart contracts using `near-sdk` v5.x
- Modern macro syntax (`#[near(contract_state)]`, `#[near]`)
- Includes Cargo.toml, deployment instructions, and unit tests
- Supports NEP-141 (FT), NEP-171 (NFT), and custom contracts
- Proper storage management and access control patterns

```

