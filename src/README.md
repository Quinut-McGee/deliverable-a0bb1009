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
