# PayFlow — streaming payroll & subscriptions on Stellar Soroban

> Built for **Stellar Hacks Full Orbit 2026** (build window: Dec 14–20 · submit due Dec 29, 20:00 UTC).

Status: **FASE 1 SELESAI** — kontrak inti terdeploy di testnet dengan smoke test live.

## What it is
Soroban contract that streams payroll/subscription payments per-second on Stellar testnet:
employer deposits → payee withdraws accrued funds anytime → cancel pays out vested share.

## Deployed (testnet)
- Contract ID: `CDHYHHHR6RBDZTFBJUB3AUFXNSSJYBGK7M4BRGKFL4RT52P7K66ZFTC7`
- Deploy tx: `85ab229a1bac3b6b71adc7fbc28b9bd64e3b26946cbd18eeb0743b382757b0a6`
- Smoke test: create stream (50 XLM, 10 menit) tx `a127533943b4803cf468dd610fc809be89ee2ec8416f727d3e0e70bf9a6c4e93`, withdraw 5 XLM oleh payee tx `2c0171e4dd8d3c0e2b3bf1c620b3be5f4fa335839c46d8d4f20adf323b4701f1`

## Contract functions
- `create_stream(employer, payee, token, amount, start, end) -> stream_id` — escrow penuh, vesting linear per detik
- `withdraw(payee, stream_id, amount)` — hanya payee, maksimal vested−withdrawn
- `top_up(employer, stream_id, amount)` — tambah deposit stream aktif
- `cancel(employer, stream_id)` — hanya employer; payee tetap dapat vested, sisanya refund
- View: `get_stream`, `vested_of_env`, `claimable_of`
- Events: `stream_created`, `withdrawn`, `stream_canceled`, `topped_up`

## How to run
```bash
# 1. Build + unit test (9 test)
cd contracts/payflow
cargo test
stellar contract build   # → target/wasm32v1-none/release/payflow_contract.wasm

# 2. Deploy ke testnet (pakai identity Anda)
stellar contract deploy --wasm target/wasm32v1-none/release/payflow_contract.wasm \
  --source <YOUR_IDENTITY> --network testnet

# 3. Smoke test (XLM native SAC testnet = CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC)
NOW=$(date +%s)
stellar contract invoke --id <CONTRACT_ID> --source <EMPLOYER> --network testnet -- \
  create_stream --employer <EMPLOYER_G> --payee <PAYEE_G> \
  --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
  --amount 5000000000 --start $((NOW-30)) --end $((NOW+570))
# → stream_id; lalu setelah ~1 menit:
stellar contract invoke --id <CONTRACT_ID> --source <PAYEE> --network testnet -- \
  withdraw --payee <PAYEE_G> --stream_id 1 --amount 500000000
```

Struktur:
- `contracts/payflow` — kontrak Soroban (lib.rs + 9 unit test)
- `scripts/` — CLI demo (tahap 2)
- `docs/DESIGN.md`, `docs/BUILD-LOG.md`
