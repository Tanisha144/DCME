# DCME — Decentralized Content Monetization Engine (ICP)

Minimal starter containing:
- **Rust canisters**: Registry, Treasury (royalty splits), Storage (chunked blobs)
- **Candid** interfaces
- **React + Tailwind** minimalist UI scaffold
- **dfx.json** config

> This is a starter kit. For production, add stable storage via `ic-stable-structures`, certified queries, ICRC-2 approvals and NFT/License canisters.

## Prereqs
- DFX https://internetcomputer.org/docs/current/developer-docs/getting-started/install/
- Rust + wasm32 target: `rustup target add wasm32-unknown-unknown`
- Node 18+

## Quickstart (local)
```bash
dfx start --background

# Build and deploy canisters
dfx deploy

# Set ledger principal (use local ledger if running, else skip for now)
# Example (replace with an actual principal for ICP ledger on localnet or devnet)
dfx canister call treasury init_ledger '(principal "ryjl3-tyaaa-aaaaa-aaaba-cai")'
```

## Frontend
```bash
cd frontend
npm i
npm run dev
```

## Canisters
- **registry**: register/search content metadata + royalty schedules.
- **treasury**: `split_and_pay(total_e8s, shares)` to fan-out ICP; returns block indexes.
- **storage**: naive chunked upload (replace with stable structures + certified HTTP for prod).

## Notes
- ICRC-1 transfer call is used; prefer ICRC-2 approve/pull pattern once your wallet supports it.
- Add NFT/License (ICRC-7) canister to mint copyright.
- Add index/discovery canister or off-chain indexer with certified roots for full text.
