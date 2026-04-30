# RemitRoot

> Programmable USDC allowances for OFW families — no Western Union, no 6% cut.

---

## Project Description
RemitRoot is a decentralized remittance management dApp built on Stellar's Soroban smart contract platform. It enables Overseas Filipino Workers (OFWs) to deposit USDC into a programmable on-chain allowance contract that automatically enforces how much their family back home can claim — and how often.
Unlike traditional remittance services (Western Union, Remitly, bank wire), RemitRoot removes the middleman entirely. The OFW sets the rules: deposit once, configure a weekly allowance amount, and the contract enforces it trustlessly. No bank account required on either end. No 6–8% transfer fee. No 1–2 day delay.
The core flow in one sentence: An OFW in Riyadh deposits 1,000 USDC into a Soroban contract, sets a 200 USDC/week claimable allowance for their family's Stellar wallet in Iloilo, and the contract releases exactly that amount every 7 days — nothing more, nothing less, enforced by code.

## Project Vision
RemitRoot's vision is to make programmable family finance a reality for the 10+ million OFWs worldwide who collectively send over $36 billion home to the Philippines annually — and the hundreds of millions of migrant workers globally who face the same problem.
We believe that financial control and financial access should not be mutually exclusive. Today, an OFW must choose between sending money home (losing 7% in fees and all spending visibility) or not sending at all. RemitRoot gives them a third option: send smarter.
The long-term vision is a world where remittances are not just cheaper — they are structured. Where a parent working abroad can ensure tuition gets paid before leisure spending happens. Where a family can build savings on-chain without needing a Filipino bank account. Where financial trust between migrant workers and their families is encoded in transparent, auditable smart contracts rather than phone calls and hope.
Stellar is the only L1 where this vision is economically viable at scale — sub-cent fees mean a 200 USDC weekly transfer doesn't get eaten by gas costs, and 5-second finality means the family isn't waiting overnight for funds to clear.

## Problem

An OFW nurse in Riyadh sends ₱15,000/month to her parents in Iloilo via Western Union, paying
6–8% in fees ($18–$24 per transfer) and waiting 1–2 days for funds to arrive. She also can't
control how the money is spent or prevent her family from draining it all at once.

## Solution

RemitRoot lets the OFW deposit USDC into a Soroban smart contract and configure a periodic
allowance (e.g. ₱5,000 every 7 days). The family's wallet can claim each period — no more,
no less. Stellar's 5-second settlement and sub-cent fees make weekly micro-remittances economically
viable for the first time.

## Future Scope
Phase 1 — Core MVP (Hackathon)

Soroban contract: deposit, weekly claim, emergency withdraw
React mobile-first frontend + Freighter wallet integration
Stellar testnet deployment with demo flow

Phase 2 — Anchor Integration (3–6 months)

Integrate with Coins.ph or GCash as a Stellar anchor so family members can cash out USDC → PHP directly to their e-wallet without touching a crypto exchange
Integrate with Bitazza (Thailand) or IndodaX (Indonesia) for regional expansion to Thai and Indonesian migrant workers

Phase 3 — Smart Allowance Rules (6–9 months)

Category-locked tranches — e.g. 100 USDC earmarked for tuition (redeemable only at school anchor address), 100 USDC for groceries, 50 USDC unrestricted
Multi-beneficiary splits — OFW splits one deposit between spouse, parents, and child's education fund in configurable percentages
Emergency override — biometric-gated emergency full release for family medical crises

Phase 4 — Savings & DeFi Layer (9–12 months)

Idle USDC in the contract earns yield via Blend Protocol (Stellar's native lending market) — OFW deposits grow between claim periods
Family can opt into an auto-savings mode where 10% of each claim is forwarded to a locked savings sub-contract
Dashboard showing total sent, total saved, and projected annual savings vs. traditional remittance services

Phase 5 — Cross-Border Expansion (12–18 months)

Extend to Indonesian TKI workers in Malaysia, Bangladeshi garment workers in UAE, Vietnamese workers in Japan — all using the same contract with localized anchor off-ramps
Partner with NGOs (Atikha, IOM) to offer financial literacy modules triggered on each claim event
On-chain credit scoring based on consistent deposit history — enabling OFW families to access microloans against their remittance track record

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