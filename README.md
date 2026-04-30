# RemitRoot

> Programmable USDC allowances for OFW families — no Western Union, no 6% cut.

---

## Problem

An OFW nurse in Riyadh sends ₱15,000/month to her parents in Iloilo via Western Union, paying
6–8% in fees ($18–$24 per transfer) and waiting 1–2 days for funds to arrive. She also can't
control how the money is spent or prevent her family from draining it all at once.

## Solution

RemitRoot lets the OFW deposit USDC into a Soroban smart contract and configure a periodic
allowance (e.g. ₱5,000 every 7 days). The family's wallet can claim each period — no more,
no less. Stellar's 5-second settlement and sub-cent fees make weekly micro-remittances economically
viable for the first time.

---

## Stellar Features Used

- **USDC transfers** — deposit and claim flows
- **Soroban smart contracts** — period enforcement, allowance logic
- **Trustlines** — recipient wallet establishes USDC trustline before claiming

---

## Target Users

- OFWs (overseas Filipino workers) in Saudi Arabia, UAE, Hong Kong, Singapore
- Sending $100–$500/month to family in PH provinces
- Pain: high fees, no spending control, anxious about family over-spending

---

## MVP Core Feature

1. OFW calls `create_or_top_up(sender, recipient, usdc, 1000, 200, 100_800)` (100,800 ledgers ≈ 7 days)
2. Contract locks 1000 USDC; only 200 USDC claimable per week
3. Family member calls `claim(sender_address)` — receives 200 USDC after 7 days
4. OFW can call `withdraw` anytime to reclaim unused balance

**Demo time: ~90 seconds with two testnet wallets**

---

## Why This Wins

OFW remittances are the #2 source of foreign currency in the Philippines ($36B/year). A
Stellar-based solution that cuts fees from 7% to <0.01% and adds spending controls hits judges
with real economic impact and a massive, underserved user base.

---

## Optional Edge

Add an **AI spending nudge**: after each claim, send an SMS via Twilio showing the recipient
their remaining balance and days until next claim — powered by Claude API for personalized messaging.

---

## Timeline

| Day | Milestone |
|-----|-----------|
| 1 | Contract + tests complete |
| 2 | Mobile-first React frontend + Freighter wallet integration |
| 3 | Testnet demo with two real phones |

---

## Prerequisites

- Rust `1.74+`
- Soroban CLI `20.x`
- Two Stellar testnet accounts (OFW + family)

---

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
  --wasm target/wasm32-unknown-unknown/release/remitroot.wasm \
  --source ofw_wallet \
  --network testnet
```

---

## Sample CLI Invocations

**Create remittance plan:**
```bash
soroban contract invoke \
  --id CONTRACT_ID \
  --source ofw_wallet \
  --network testnet \
  -- create_or_top_up \
  --sender GOFW... \
  --recipient GFAMILY... \
  --token GUSDC... \
  --deposit_amount 1000 \
  --allowance_per_period 200 \
  --period_ledgers 100800
```

**Family claims weekly allowance:**
```bash
soroban contract invoke \
  --id CONTRACT_ID \
  --source family_wallet \
  --network testnet \
  -- claim \
  --sender GOFW...
```

---

## Deployed Contract Links
https://stellar.expert/explorer/testnet/tx/6c2265b455bb597bd9dca758a15a7bca4d1492eaa89849d18eb32a4fa73eb47b
https://lab.stellar.org/r/testnet/contract/CDRR2XVJRCJ342M2VKH3B332CU7V7JBIQC2K6H7SNN553B6BZXWXTJDW


## License

MIT