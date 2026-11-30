# Solana Staking (Anchor + Native)

SOL staking program with PDA vault. Flow: `init` -> `stake` -> `claim_points` -> `unstake`.

| Instruction    | System Program CPI                    |
|----------------|---------------------------------------|
| `init`         | `create_account` (stake PDA)          |
| `stake`        | `transfer` (user signs)               |
| `unstake`      | `transfer` (vault PDA signs)          |
| `claim_points` | none (accrues lamport-seconds; ÷1e9 = 1 point/SOL/sec) |

Note: the vault is a 0-data system account, so it must hold 0 or >= 890,880 lamports (rent minimum). First stake must be at least that, and a partial unstake can't leave less.

PDAs: `stake = ["stake", user]`, `vault = ["vault", user]`.

## Anchor
```bash
cd anchor && yarn && anchor keys sync && anchor test
```

## Native
```bash
cd native && cargo test-sbf     # or: cargo build-sbf
```
