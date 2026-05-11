# soroban-stream

Drips-style token streaming on Stellar/Soroban. Continuously stream any Soroban token to a recipient at a fixed rate per second.

## How it works

1. Sender approves `rate × duration` tokens to the contract
2. Call `create(sender, recipient, token, rate_per_sec, duration_secs)`
3. Recipient calls `withdraw(id)` at any time to claim accrued tokens

## Build

```bash
cargo build --target wasm32-unknown-unknown --release
```

## Test

```bash
cargo test
```

## Drips

Claimable on [Drips Network](https://drips.network) — stream funding to this open-source contract template.
