<div align="center">

# SOLANA STAKING CONTRACT

### One protocol. Two implementations.

A SOL staking program built from scratch using **Anchor Framework**
and **Native Rust**, exploring the internals of Solana's on-chain
architecture, PDA-controlled vaults and cross-program invocations.

![Solana](https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Anchor](https://img.shields.io/badge/Anchor-0.31.1-6366F1?style=for-the-badge)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)

![Network](https://img.shields.io/badge/Network-Localnet%20%2F%20Devnet-14F195?style=flat-square)
![Architecture](https://img.shields.io/badge/Architecture-On--Chain-9945FF?style=flat-square)
![Status](https://img.shields.io/badge/Status-Experimental-orange?style=flat-square)

---

[Overview](#overview) ·
[Architecture](#system-architecture) ·
[Comparison](#anchor-vs-native) ·
[Installation](#getting-started) ·
[Testing](#testing)

</div>

## Overview

What happens when you build the same Solana smart contract
with and without Anchor?

This repository explores exactly that.

The staking protocol allows users to deposit SOL into
program-controlled vaults, accumulate time-based staking
points, and withdraw their staked SOL.

Both implementations follow the same business logic while
taking fundamentally different approaches to account
management, instruction processing and serialization.

| Implementation | Description |
| :--- | :--- |
| [⚓ Anchor](./anchor) | Framework-assisted development with declarative account constraints and CPI abstractions. |
| [🦀 Native Rust](./native) | Low-level Solana development with explicit instruction processing, account validation and serialization. |

## Core Features

- PDA-controlled SOL vaults.
- User-specific on-chain staking accounts.
- SOL deposits and withdrawals through System Program CPIs.
- Time-weighted staking points.
- Deterministic account derivation.
- Checked arithmetic and error handling.
- Handling of pre-funded stake PDAs.
- Independent test suites for both implementations.

---

## System Architecture

### 01 — With Anchor Framework

<div align="center">

<img src="./assets/staking-with-anchor.png" width="100%" alt="Anchor Staking System Architecture"/>

</div>

Anchor abstracts much of Solana's low-level account handling
through macros, declarative constraints and typed account
structures.

```text
User / Client
      │
      ▼
Signed Transaction
      │
      ▼
Anchor Program
      │
      ├── Account Validation
      ├── PDA Constraints
      └── Instruction Dispatch
      │
      ▼
Staking Logic
      │
      ▼
System Program CPI (when required)
      │
      ▼
On-chain State
```

<details>
<summary><b>Explore Anchor implementation details</b></summary>

<br/>

- `#[program]` handles instruction dispatch.
- `#[derive(Accounts)]` defines account validation.
- `#[account(init)]` initializes the stake PDA.
- `Signer<'info>` validates the user signature.
- `CpiContext::new()` handles deposits.
- `CpiContext::new_with_signer()` handles withdrawals.
- Anchor automatically handles account serialization.
- PDA bumps are stored inside the stake account.

**Source:** [anchor/programs/staking/src/lib.rs](./anchor/programs/staking/src/lib.rs)

</details>

### 02 — Without Anchor (Native Rust)

<div align="center">

<img src="./assets/staking-without-anchor.png" width="100%" alt="Native Rust Staking System Architecture"/>

</div>

The native implementation removes framework abstractions
and interacts directly with the Solana runtime through
the `solana-program` crate.

```text
User / Client
      │
      ▼
Borsh-encoded Instruction
      │
      ▼
Native Rust Entrypoint
      │
      ├── Manual Signer Validation
      ├── PDA Derivation & Verification
      ├── Instruction Deserialization
      └── Stake Account Ownership Check
      │
      ▼
Staking Logic
      │
      ▼
invoke() / invoke_signed() (when required)
      │
      ▼
Borsh State Serialization
```

<details>
<summary><b>Explore Native implementation details</b></summary>

<br/>

- `entrypoint!(process)` registers the program entrypoint.
- `AccountInfo` provides access to on-chain accounts.
- `Pubkey::find_program_address()` derives PDAs.
- Borsh deserializes incoming instructions.
- `create_account` explicitly initializes the stake PDA.
- `invoke()` executes user-authorized transfers.
- `invoke_signed()` enables PDA-authorized withdrawals.
- Account state is manually serialized using Borsh.

**Source:** [native/src/lib.rs](./native/src/lib.rs)

</details>

---

## Protocol Lifecycle

```mermaid
flowchart LR
    A[Initialize Account] --> B[Stake SOL]
    B --> C[Vault PDA]
    B --> D[Accumulate Points]
    D --> E[Claim Points]
    D --> F[Unstake SOL]
    F --> G[User Wallet]
    F --> H[Update Stake Balance]
    E --> I[Update Stored Points]

    style A fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    style B fill:#ede9fe,stroke:#7c3aed,color:#4c1d95
    style C fill:#ede9fe,stroke:#7c3aed,color:#4c1d95
    style D fill:#fef3c7,stroke:#d97706,color:#78350f
    style E fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    style F fill:#fee2e2,stroke:#dc2626,color:#7f1d1d
    style G fill:#dcfce7,stroke:#16a34a,color:#14532d
```

### Program Instructions

| Instruction | Arguments | Operation |
| :--- | :--- | :--- |
| `init` | None | Initialize the user's staking state. |
| `stake` | `amount: u64` | Accrue points and deposit SOL into the vault. |
| `unstake` | `amount: u64` | Accrue points and withdraw SOL using PDA authorization. |
| `claim_points` | None | Update accumulated staking points. |

<details>
<summary><b>How does staking work?</b></summary>

<br/>

1. The user signs a staking transaction.
2. The program validates the required accounts.
3. Previously earned points are calculated.
4. A System Program CPI transfers SOL to the vault PDA.
5. The user's recorded staked balance is increased.
6. The updated state is persisted on-chain.

</details>

<details>
<summary><b>How does unstaking work?</b></summary>

<br/>

1. The user requests a withdrawal.
2. The program validates the accounts and signature.
3. Outstanding staking points are accrued.
4. The requested amount is checked against the recorded balance.
5. The vault PDA authorizes the transfer using its seeds.
6. SOL is returned to the user's wallet.
7. The updated state is persisted on-chain.

Failed instructions revert their state changes.

</details>

---

## Program Derived Addresses

The protocol uses two deterministic PDAs for every user.

```mermaid
flowchart TD
    U[User Public Key] --> S["Seeds: stake + user"]
    U --> V["Seeds: vault + user"]

    S --> SP[Stake PDA]
    V --> VP[Vault PDA]

    SP --> SD["Owner · Amount · Points · Timestamp"]
    VP --> SOL[Deposited SOL]

    style U fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    style SP fill:#ede9fe,stroke:#7c3aed,color:#4c1d95
    style VP fill:#ede9fe,stroke:#7c3aed,color:#4c1d95
    style SOL fill:#dcfce7,stroke:#16a34a,color:#14532d
```

| Account | Seeds | Account Owner | Purpose |
| :--- | :--- | :--- | :--- |
| Stake PDA | `["stake", user]` | Staking Program | Stores staking state. |
| Vault PDA | `["vault", user]` | System Program | Custodies deposited SOL. |

The vault has no private key. The staking program authorizes
outgoing transfers through PDA signer seeds during a CPI.

### On-chain State

```rust
pub struct StakeAccount {
    pub owner: Pubkey,
    pub amount: u64,
    pub points: u128,
    pub last_update: i64,
}
```

The Anchor implementation additionally stores:

```rust
pub bump: u8,
pub vault_bump: u8,
```

| Field | Description |
| :--- | :--- |
| `owner` | Public key of the user. |
| `amount` | Currently staked lamports. |
| `points` | Accumulated lamport-seconds. |
| `last_update` | Timestamp of the last accrual. |
| `bump` | Stake PDA bump — Anchor only. |
| `vault_bump` | Vault PDA bump — Anchor only. |

### Staking Points Mechanism

Points are calculated according to the staked amount
and the elapsed staking duration.

```text
elapsed_time = max(0, current_time - last_update)

points += staked_lamports × elapsed_time

last_update = current_time
```

For example, staking 2 SOL for 60 seconds accumulates
120 billion lamport-seconds, equivalent to 120 normalized
staking points.

Points are accrued before every balance modification,
ensuring the calculation uses the correct staking amount.

> Points are accounting units only. No reward tokens
> are minted or distributed by this program.

---

## Anchor vs Native

| Component | Anchor | Native Rust |
| :--- | :--- | :--- |
| Framework | Anchor 0.31.1 | solana-program 2.1 |
| Instruction dispatch | `#[program]` | Borsh enum |
| Account validation | Declarative constraints | Manual validation |
| Account access | Typed accounts | `AccountInfo` |
| PDA verification | Seeds constraints | Explicit derivation |
| Account creation | `#[account(init)]` | `create_account` CPI |
| Deposits | `CpiContext::new()` | `invoke()` |
| Withdrawals | `CpiContext::new_with_signer()` | `invoke_signed()` |
| Serialization | Anchor + Borsh | Manual Borsh |
| Discriminator | 8 bytes | None |
| Stake account size | 74 bytes | 64 bytes |
| Testing | TypeScript | Rust |
| Boilerplate | Lower | Higher |
| Runtime control | Framework-assisted | Explicit |

> Anchor improves development ergonomics, while native
> Rust provides a deeper understanding of Solana's
> execution model and account architecture.

---

## Tech Stack

<div align="center">

### On-chain Development

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Solana](https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white)
![Anchor](https://img.shields.io/badge/Anchor-512DA8?style=for-the-badge)
![Borsh](https://img.shields.io/badge/Borsh-Serialization-334155?style=for-the-badge)

### Testing & Tooling

![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
![Mocha](https://img.shields.io/badge/Mocha-8D6748?style=for-the-badge&logo=mocha&logoColor=white)
![Chai](https://img.shields.io/badge/Chai-A30701?style=for-the-badge&logo=chai&logoColor=white)
![Cargo](https://img.shields.io/badge/Cargo-000000?style=for-the-badge&logo=rust&logoColor=white)
![Yarn](https://img.shields.io/badge/Yarn-2C8EBB?style=for-the-badge&logo=yarn&logoColor=white)
![Tokio](https://img.shields.io/badge/Tokio-18181B?style=for-the-badge)

</div>

---

## Project Structure

```text
Solana-staking-Contract/
│
├── anchor/
│   ├── programs/
│   │   └── staking/
│   │       ├── src/
│   │       │   └── lib.rs
│   │       └── Cargo.toml
│   ├── tests/
│   │   └── staking.ts
│   ├── Anchor.toml
│   ├── Cargo.toml
│   ├── package.json
│   └── tsconfig.json
│
├── native/
│   ├── src/
│   │   └── lib.rs
│   ├── tests/
│   │   └── staking.rs
│   └── Cargo.toml
│
├── assets/                    # Add architecture diagrams
│   ├── staking-with-anchor.png
│   └── staking-without-anchor.png
│
├── .gitignore
└── README.md
```

---

## Getting Started

### Prerequisites

| Tool | Installation |
| :--- | :--- |
| Rust & Cargo | [rustup.rs](https://rustup.rs) |
| Solana CLI | [Installation Guide](https://solana.com/docs/intro/installation) |
| Anchor CLI | [Installation Guide](https://www.anchor-lang.com/docs/installation) |
| Node.js | [nodejs.org](https://nodejs.org) |
| Yarn | [yarnpkg.com](https://yarnpkg.com) |

Windows users are recommended to use WSL2 with Ubuntu.

### Clone Repository

```bash
git clone https://github.com/swastikjha008-jpg/Solana-staking-Contract.git

cd Solana-staking-Contract
```

<details open>
<summary><b>⚓ Build with Anchor</b></summary>

<br/>

```bash
cd anchor

yarn install

anchor keys sync

anchor build

anchor test
```

If you do not have a local Solana keypair:

```bash
solana-keygen new
```

</details>

<details open>
<summary><b>🦀 Build with Native Rust</b></summary>

<br/>

```bash
cd native

cargo build-sbf

cargo test-sbf
```

</details>

---

## Testing

Both implementations include independent tests covering
the core staking lifecycle.

| Test Scenario | Anchor | Native |
| :--- | :---: | :---: |
| Initialize stake account | ✅ | ✅ |
| Deposit SOL into vault | ✅ | ✅ |
| Execute points accrual | ✅ | ✅ |
| Assert positive points | ✅ | — |
| Withdraw using PDA signature | ✅ | ✅ |
| Verify vault balance | ✅ | ✅ |
| Reject excessive withdrawal | ✅ | ✅ |

<details>
<summary><b>Test frameworks</b></summary>

<br/>

**Anchor**

- TypeScript
- Mocha
- Chai
- Local Solana validator

[Test source](./anchor/tests/staking.ts)

**Native**

- Rust
- Tokio
- solana-program-test

[Test source](./native/tests/staking.rs)

</details>

The table represents test coverage in the repository,
not independently verified execution results.

---

## Error Handling

| Failure Condition | Anchor | Native |
| :--- | :--- | :--- |
| Arithmetic overflow | `StakeError::Math` | `ArithmeticOverflow` |
| Insufficient staked balance | `StakeError::Insufficient` | `InsufficientFunds` |
| Invalid PDA | Seeds constraint error | `InvalidSeeds` |
| Missing signature | Signer constraint error | `MissingRequiredSignature` |

## Security & Limitations

- User-specific deterministic PDAs.
- PDA-authorized vault withdrawals.
- Checked arithmetic for stake balances and points.
- Signer and account validation.
- Rent-exemption requirements apply to the vault.
- The default Anchor program ID must be replaced before deployment.
- No reward token distribution or validator delegation is implemented.

> [!WARNING]
> This repository is an educational implementation of
> SOL custody and time-based staking accounting.
> It has not undergone a professional security audit.
> Do not deploy it with real funds on mainnet.

---

## Learning Objectives

This project explores the fundamental building blocks
of Solana program development:

- Solana's account-based execution model.
- Program Derived Addresses (PDAs).
- Cross-Program Invocations (CPIs).
- On-chain state management.
- Borsh serialization and deserialization.
- Rust-based smart contract development.
- Framework abstractions versus native implementations.
- Smart contract testing and error handling.

---

<div align="center">

### Built to understand Solana beyond the abstractions.

**Rust · Solana · Anchor · Web3**

[![GitHub](https://img.shields.io/badge/GitHub-Swastik%20Jha-181717?style=for-the-badge&logo=github)](https://github.com/swastikjha008-jpg)
[![Portfolio](https://img.shields.io/badge/Portfolio-Explore%20My%20Work-6366F1?style=for-the-badge&logo=vercel)](https://hey-swastik.vercel.app)

If you found this repository useful, consider leaving a ⭐.

</div>
