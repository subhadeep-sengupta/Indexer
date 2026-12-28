# Progress log

## Goal
Build a standalone BUIDL indexer (generalizable to any SPL / Token-2022 mint `M`) for the 30-Day RWA Yield & Compliance Audit (00:00 UTC snapshots, 30-day TWAB, closed accounts, transfers > $10k).

## My background
- Anchor smart contracts: about 1.5 years; building seriously on Solana: about 1 year
- Full-stack TypeScript with Express and Postgres, not yet production grade
- Rust backend: started from Luca Palmieri's book, rusty

## Project state
- Rust workspace scaffolded (`Cargo.toml`, `compose.yml`, `src/main.rs`, `src/deserialize.rs`)
- `getSignaturesForAddress` and `getTransaction` both compile, run, and deserialize into typed structs (`TransactionResult`, `TransactionMeta`, `TokenBalance`, `UiTokenAmount`)
- Next step: filter `preTokenBalances`/`postTokenBalances` by `BUIDL_MINT` and compute balance deltas per account/owner

## Concepts I can explain and apply
- On-chain mint verification: Token-2022, 6 decimals, extensions (`mintCloseAuthority`, `permanentDelegate`, `transferHook`, `metadataPointer`, `tokenMetadata`)
- Inspecting `getSignaturesForAddress` and `getTransaction` (`preTokenBalances`/`postTokenBalances`)
- `CloseAccount` omits the mint address from its account keys
- Filtering `preTokenBalances`/`postTokenBalances` by mint is needed because one tx can touch multiple mints
- Rust module wiring (`mod deserialize;`) and `serde::Deserialize` (`#[serde(rename_all = "camelCase")]`, nested structs matching JSON objects/arrays, `Option` for nullable RPC fields)
- `uiTokenAmount.amount` is a string (not a number) to preserve `u64` precision beyond 53-bit JS/JSON floats; `accountIndex` maps to `accountKeys` while `owner` is the wallet address

## Shaky or open questions
- Computing `preTokenBalances`/`postTokenBalances` deltas in Rust (newly opened / closed accounts)
- How to handle inactive holders (no txs in last 30 days) during backfill

## Question scores (recent)
- 2/5 (dotenvy, reqwest, bacon async error, serde layout)
- 3/5 (rust-analyzer mod, Vec iteration, blockTime error, -32601 Method not found)

## Last session
- Built `src/main.rs` + `src/deserialize.rs` to fetch and deserialize the latest 5 signatures for BUIDL and wired up the `getTransaction` loop.

## Next starting question
Run the `getTransaction` loop, inspect one real `preTokenBalances`/`postTokenBalances` payload in Rust, and extract the balance deltas for `BUIDL_MINT`.
