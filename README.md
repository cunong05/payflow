# PayFlow — streaming payroll & subscriptions on Stellar Soroban

> Built for **Stellar Hacks Full Orbit 2026** (build window: Dec 14–20 · submit due Dec 29, 20:00 UTC).

Status: **PREP** — implementation starts Dec 14 per event rules. Design: docs/DESIGN.md

## What it is
Soroban contract that streams payroll/subscription payments per-second on Stellar testnet:
employer deposits → payee withdraws accrued funds anytime → cancel pays out vested share.
Plus subscription mode: stream auto-renews from employer's deposit balance.

## Planned structure (implemented during build window)
- contracts/payflow — Soroban smart contract (open stream / withdraw / cancel / renew)
- scripts — CLI demo (employer ↔ employee end-to-end on testnet)
- docs — design doc + build log

## How to run
TBD — contract ID + tx hash will be recorded here right after the first testnet deploy.
