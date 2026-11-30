<div align="center">

# Solana Staking Program

**A SOL staking program with PDA-controlled vaults, built twice: with Anchor and as a native Solana program.**

![Solana](https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white)
![Anchor](https://img.shields.io/badge/Anchor-0.31.1-512DA8?style=for-the-badge)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
![Mocha](https://img.shields.io/badge/Mocha-8D6748?style=for-the-badge&logo=mocha&logoColor=white)
![Status](https://img.shields.io/badge/network-localnet%20%2F%20devnet-lightgrey?style=for-the-badge)

</div>

---

## Overview

Users deposit SOL into a vault that only the program can spend from, and earn points in proportion to how much they stake and for how long. The same logic is implemented in two ways so the trade-offs are easy to compare:

| | [`anchor/`](./anchor) | [`native/`](./native) |
|---|---|---|
| Framework | Anchor 0.31.1 | `solana-program` 2.1 |
| Account validation | Declarative (`#[derive(Accounts)]`) | Manual checks |
| Serialization | Anchor (Borsh + 8-byte discriminator) | Borsh |
| Instruction dispatch | `#[program]` macro | Borsh-encoded `enum` |
| System Program CPI | `anchor_lang::system_program` helpers | `invoke` / `invoke_signed` |
| Account creation | `#[account(init)]` | Explicit `create_account` CPI |
| Tests | TypeScript (Mocha + Chai) on a local validator | Rust (`solana-program-test`) |

## Tech Stack

- **On-chain:** Rust, Anchor, `solana-program`, Borsh
- **Testing:** TypeScript, Mocha, Chai, `@coral-xyz/anchor`, `solana-program-test`, Tokio
- **Tooling:** Solana CLI, Anchor CLI (AVM), Yarn, Cargo (`build-sbf` / `test-sbf`)

## Program Design

### PDAs

| Account | Seeds | Owner | Purpose |
|---|---|---|---|
| `stake` | `["stake", user]` | Staking program | Stores the user's staked amount and points |
| `vault` | `["vault", user]` | System Program | Holds the staked SOL; only the program can sign for it |

### State: `StakeAccount`

| Field | Type | Description |
|---|---|---|
| `owner` | `Pubkey` | Wallet that owns this stake |
| `amount` | `u64` | Lamports currently staked |
| `points` | `u128` | Accrued lamport-seconds (divide by 1e9 for 1 point per SOL per second) |
| `last_update` | `i64` | Unix timestamp of the last accrual |
| `bump`, `vault_bump` | `u8` | Cached PDA bumps (Anchor version only) |

### Instructions

| Instruction | Args | System Program CPI | Signer |
|---|---|---|---|
| `init` | none | `create_account` for the stake PDA | stake PDA |
| `stake` | `amount: u64` | `transfer` from user to vault | user |
| `unstake` | `amount: u64` | `transfer` from vault to user | vault PDA (seeds) |
| `claim_points` | none | none | user |

Points are accrued before every balance change, so the rate always applies to the correct amount.

### Errors

| Condition | Anchor | Native |
|---|---|---|
| Arithmetic overflow | `StakeError::Math` | `ArithmeticOverflow` |
| Unstaking more than staked | `StakeError::Insufficient` | `InsufficientFunds` |
| Wrong PDA passed | Anchor seeds constraint | `InvalidSeeds` |
| Missing signature | Anchor `Signer` check | `MissingRequiredSignature` |

## Anchor vs Native

**Anchor version** (`anchor/programs/staking/src/lib.rs`)
Account constraints (seeds, bumps, signers, `init`) are declared on the account structs, so no manual validation code is needed. The CPI helpers wrap the System Program calls, and `init` handles the case where the PDA has already been pre-funded.

**Native version** (`native/src/lib.rs`)
Everything Anchor does implicitly is written out: PDA derivation and comparison, signer and owner checks, instruction decoding, account creation, and serialization. It is a useful reference for what Anchor generates. The CPIs are still required because only the System Program can move SOL out of a user's wallet. The `init` path also handles a pre-funded PDA by falling back to `transfer`, `allocate` and `assign`.

## Project Structure

```
solana-staking/
├── anchor/
│   ├── Anchor.toml
│   ├── Cargo.toml
│   ├── package.json
│   ├── tsconfig.json
│   ├── programs/staking/
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   └── tests/staking.ts
├── native/
│   ├── Cargo.toml
│   ├── src/lib.rs
│   └── tests/staking.rs
├── .gitignore
└── README.md
```

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs) and the [Solana CLI](https://solana.com/docs/intro/installation)
- [Anchor CLI](https://www.anchor-lang.com/docs/installation) 0.31.x
- Node.js 18+ and Yarn
- A local keypair at `~/.config/solana/id.json` (`solana-keygen new`)
- On Windows, use WSL (Ubuntu)

### Anchor

```bash
cd anchor
yarn install
anchor keys sync     # generates your own program ID in lib.rs and Anchor.toml
anchor build
anchor test          # starts a local validator, deploys, runs the suite
```

### Native

```bash
cd native
cargo build-sbf
cargo test-sbf
```

## Tests

| Case | Anchor | Native |
|---|---|---|
| Initialize stake account | yes | yes |
| Stake SOL into the vault | yes | yes |
| Accrue points | yes | yes (claim succeeds) |
| Unstake with PDA signature | yes | yes |
| Reject unstaking more than staked | yes | yes |

## Notes and Limitations

- **Rent minimum:** the vault is a system account with no data, so it must hold either 0 or at least 890,880 lamports. The first stake must meet that minimum, and a partial unstake cannot leave less than that behind. Unstaking the full balance always works.
- **Points only:** `claim_points` updates the stored total. No reward token is minted.
- **Program ID:** the ID in the repository is the Anchor template default. Run `anchor keys sync` before deploying.
- **Unaudited:** this is a learning project and has not been audited. Do not use it with real funds on mainnet.

<sub>Suggested GitHub topics: `solana` `anchor` `rust` `smart-contracts` `staking` `pda` `cpi` `web3` `blockchain` `typescript`</sub>
