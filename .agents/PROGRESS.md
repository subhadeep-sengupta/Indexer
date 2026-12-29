# Progress log

## Goal
Build a standalone BUIDL indexer (generalizable to any SPL / Token-2022 mint `M`) for the 30-Day RWA Yield & Compliance Audit (00:00 UTC snapshots, 30-day TWAB, closed accounts, transfers > $10k).

## My background
- Anchor smart contracts: about 1.5 years; building seriously on Solana: about 1 year
- Full-stack TypeScript with Express and Postgres, not yet production grade
- Rust backend: started from Luca Palmieri's book, rusty

## Project state
- Rust workspace scaffolded (`Cargo.toml`, `compose.yml`, `src/main.rs`, `src/deserialize.rs`)
- `getSignaturesForAddress` and `getTransaction` deserialize into typed structs and compute per-account `BUIDL_MINT` balance deltas (`post - pre` in `i128` base units)
- Next step: design the Postgres schema for snapshots, TWAB, closed accounts, and >$10k transfers

## Concepts I can explain and apply
- On-chain mint verification: Token-2022, 6 decimals, extensions (`mintCloseAuthority`, `permanentDelegate`, `transferHook`, `metadataPointer`, `tokenMetadata`)
- Inspecting `getSignaturesForAddress` and `getTransaction` (`preTokenBalances`/`postTokenBalances`)
- `CloseAccount` omits the mint address from its account keys
- Filtering `preTokenBalances`/`postTokenBalances` by mint is needed because one tx can touch multiple mints
- Rust module wiring (`mod deserialize;`) and `serde::Deserialize` (`#[serde(rename_all = "camelCase")]`, nested structs matching JSON objects/arrays, `Option` for nullable RPC fields)
- `uiTokenAmount.amount` is a string (not a number) to preserve `u64` precision beyond 53-bit JS/JSON floats; `accountIndex` maps to `accountKeys` while `owner` is the wallet address
- Computing `pre`/`post` deltas in Rust using `HashMap::entry(...).or_insert(...)` keyed by `account_index` (defaulting missing `pre` or `post` to `0` for new/closed accounts)

## Shaky or open questions
- Separating transfers from mints/burns for compliance (>$10k transfers) via `instructions`/`innerInstructions`
- Postgres schema design (storing balance history, snapshots, TWAB, closed accounts, idempotency)
- How to handle inactive holders (no txs in last 30 days) during backfill

## Question scores (recent)
- 2/5 (dotenvy, reqwest, bacon async error, serde layout, meta nesting, schema/TWAB definitions)
- 3/5 (rust-analyzer mod, Vec iteration, blockTime error, -32601 Method not found, HashMap entry/delta)

## Last session
- Computed and printed per-account `BUIDL_MINT` balance deltas (`post - pre` in `i128` base units) across 5 real transactions in `src/main.rs`.
- Covered definitions/math for 00:00 UTC snapshots, 30-day TWAB, and why closed accounts must be preserved in an event log.

## Next starting question
Pick the composite primary key `(tx_column, account_column)` and column list for the balance-changes table to support snapshots, TWAB, and closed accounts.
