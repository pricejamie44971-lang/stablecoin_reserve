# stablecoin_reserve

## Project Title
stablecoin_reserve

## Project Description
Stablecoins are only as trustworthy as the reserves that back them. In practice,
the holders of a stablecoin have no on-chain way to verify that the issuer
actually holds enough off-chain collateral to honour every unit in circulation.
`stablecoin_reserve` is a Soroban smart contract that closes that transparency
gap for Stellar-based stablecoins. Custodians register on-chain, deposit and
withdraw reserves across multiple assets, and independent auditors publish
signed attestations describing the latest total backing and total supply. The
contract exposes a queryable reserve ratio so that any wallet, dashboard, or
regulator can verify the peg health in real time. It is a proof-of-reserves
tracker for the stablecoin peg itself, and is intentionally distinct from an
insurance or coverage pool: there is no claims engine and no slashing — only a
transparent, append-only ledger of reserves and attestations.

## Project Vision
The long-term goal of `stablecoin_reserve` is to become the canonical,
on-chain transparency layer for fiat-pegged and crypto-backed stablecoins on
Stellar. By turning reserve disclosures into verifiable, public, append-only
data points, the project aims to:

- make under-collateralisation detectable within minutes rather than months,
- give independent auditors a tamper-proof channel to publish their reports,
- enable DeFi protocols, payment apps, and regulators to gate interactions on
  a healthy reserve ratio, and
- restore user trust in the stablecoin peg by making the backing auditable by
  anyone with a Stellar wallet.

## Key Features
- **Multi-asset reserve tracking** — custodians can record deposits and
  withdrawals of any number of Stellar asset contracts (USDC, XLM, BTC, fiat
  tokenised assets, etc.) under a single global ledger.
- **Authorised custodian registry** — addresses are added through an
  on-chain, auth-gated `add_custodian` flow; only registered custodians can
  mutate the reserve ledger.
- **Auditor attestations** — auditors sign snapshots of `total_backing` and
  `total_supply` together with a `report_hash` symbol that links to the full
  off-chain proof-of-reserves document. Each attestation bumps a public
  counter and timestamps itself from the ledger.
- **Queryable reserve ratio** — `reserve_ratio()` returns the live ratio in
  basis points (bps) derived from the most recent attestation, so any dApp or
  front-end can display peg health on demand.
- **Read-only transparency** — `is_custodian`, `reserve_balance`,
  `attestation_count`, and `latest_report_hash` are public, gas-light
  read-only views that auditors, regulators, and end users can call without
  authentication.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** finance dApp — see `contracts/stablecoin_reserve/src/lib.rs` for the full stablecoin_reserve business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CAE4O5BQW4HRDGXM2Y6ETVETFBMKHI54Z6B7E5YFURS4PNIJCM3PWVOJ`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/098b35e7bbbd77c6cc9404c73f4b58e350f6b83d9c9707a97c13bba946840a58`

## Future Scope
- **Multi-auditor consensus** — require `N` of `M` auditors to sign an
  attestation before the new `total_backing` / `total_supply` snapshot is
  accepted, removing single-point-of-failure trust in any one auditor.
- **Scheduled re-attestation** — automatically flag the contract as
  "stale" once a configurable number of ledgers have passed since the last
  attestation, so front-ends can warn users about outdated peg data.
- **Per-custodian attribution** — break the global reserve ledger down by
  custodian so the public can see concentration risk across issuers.
- **Cross-chain proof mirroring** — emit events or store references that
  mirror the reserve snapshot to other chains, so the same peg health can be
  consumed by non-Stellar dApps.
- **Governance module** — a plug-in interface that lets a DAO or multisig
  rotate custodians, slash misbehaving auditors, or pause the registry
  during incident response.
- **Optional on-chain collateral** — an extension mode that holds token
  collateral directly inside the contract and supports
  `deposit_reserve` / `withdraw_reserve` flows backed by real Soroban
  `token` contract transfers.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `stablecoin_reserve` (finance)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
