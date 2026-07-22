# TanahChain

A Soroban-based digital land title registry that lets smallholder farmers and rural
landowners turn informal paper titles into bank-verifiable, on-chain collateral.

## Problem

A rice farmer in rural Central Java, Indonesia holds only a decades-old paper land
certificate ("Girik") that was never formally registered with the National Land
Agency. When he tries to use the land as collateral for a $2,000 loan to buy
irrigation equipment, the bank rejects it outright because ownership can't be
verified — pushing him toward informal lenders and predatory interest rates.

## Solution

A village cooperative agent surveys the plot once and registers it as a digital
title on a Soroban contract, tied to a GPS geo-hash. Ownership, every transfer,
full sale history, and any mortgage lien are recorded immutably on-chain, so a
bank can verify title status and register a lien in seconds instead of weeks.
A lien automatically blocks resale until the loan is repaid and the lender
releases it on-chain.

## Timeline (suggested bootcamp build)

- Day 1: Contract design, `register_title` / `get_owner` / `get_title`
- Day 2: `transfer_title` + on-chain sale history
- Day 3: `create_mortgage` / `release_mortgage` lien logic
- Day 4: Tests, mobile-first demo UI (agent registration flow + bank lien check)
- Day 5: Polish, testnet deployment, demo script

## Stellar Features Used

- **Soroban smart contracts** — core title, transfer, and lien logic
- **USDC transfers** — mortgage repayment flow (off-contract, referenced by lien release)

## Vision and Purpose

Roughly a majority of land in many developing regions is held informally, cutting
its owners off from formal credit. TanahChain doesn't replace national land
agencies — it gives village cooperatives a low-cost, tamper-proof way to record
title status that banks and lenders can trust immediately, unlocking
collateral-backed credit for people who currently have none.

## Prerequisites

- Rust (`rustup` with the `wasm32-unknown-unknown` target)
- Soroban CLI (v21 or later recommended)

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli
```

## Build

```bash
soroban contract build
```

## Test

```bash
cargo test
```

## Deploy to Testnet

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/tanahchain.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet
```

## Sample CLI Invocations (dummy arguments)

Initialize the registry with an admin (the registrar agent's address):

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <ADMIN_SECRET_KEY> \
  --network testnet \
  -- initialize \
  --admin <ADMIN_ADDRESS>
```

Register a new title:

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <ADMIN_SECRET_KEY> \
  --network testnet \
  -- register_title \
  --owner <FARMER_ADDRESS> \
  --plot_id "JTG-0451" \
  --geo_hash "qqggxyz1"
```

Create a mortgage lien:

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <FARMER_SECRET_KEY> \
  --network testnet \
  -- create_mortgage \
  --title_id 0 \
  --lender <BANK_ADDRESS> \
  --amount 20000000000
```

## License

MIT
🔗 https://stellar.expert/explorer/testnet/tx/b2b45b3bfcdd3fdecda1c229d0896de6ba2d091190887a0c4679661d390ea91d
🔗 https://lab.stellar.org/r/testnet/contract/CA4JLVBLU5GBXYXC2KDUYHXQGXXIMKCW2UO6ATV2YHA623XJJENQ5BVG
