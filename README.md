# PayFlow — streaming payroll & subscriptions on Stellar Soroban

> Built for **Stellar Hacks Full Orbit 2026** (submit due Dec 29, 20:00 UTC).

Status: **FASE 2 SELESAI** — kontrak inti live di testnet, integration test 2-akun lengkap (create → withdraw parsial → non-payee ditolak → top-up → cancel), demo one-command jalan end-to-end.

## What it is
Soroban contract that streams payroll/subscription payments per-second on Stellar testnet: employer deposits → payee withdraws accrued funds anytime → cancel pays out vested share and refunds the rest. Escrow penuh di kontrak, vesting linear per detik, akses ketat (hanya payee withdraw, hanya employer top-up/cancel).

## Who it's for
- **Employers/founders** paying freelancers, part-timers, or DAO contributors per detik tanpa jalankan payroll berkala.
- **Subscriptions/SaaS** yang ingin tagihan berkelanjutan dengan escrow on-chain.

## Deployed (testnet)
- Contract ID: `CDHYHHHR6RBDZTFBJUB3AUFXNSSJYBGK7M4BRGKFL4RT52P7K66ZFTC7`
- Explorer: https://stellar.expert/explorer/testnet/contract/CDHYHHHR6RBDZTFBJUB3AUFXNSSJYBGK7M4BRGKFL4RT52P7K66ZFTC7
- Deploy tx: `85ab229a1bac3b6b71adc7fbc28b9bd64e3b26946cbd18eeb0743b382757b0a6`

### Live integration demo (2 akun, 14 Des 2026) — stream_id 2 & 3
| Aksi | Sumber | Hasil | Tx hash |
|---|---|---|---|
| create_stream 600 XLM / 10 menit | employer GAIZY… → payee GAONQ… | stream_id 2 | `57e4481fbada3df9be71b3aed10fb3c1d2497d47428f8cd29b67829d0b19f3d4` |
| withdraw parsial 5 XLM | payee | OK, vested berkurang | `2f299d3bc464c5ff70441e1179c47cb900e9ba535d04c8c44901a3fe555ca897` |
| withdraw oleh non-payee | intruder GDCV… | **DITOLAK** `Error(Contract, #4) NotPayee` (simulasi ditolak, tidak ada tx) | — |
| top_up 100 XLM | employer | OK | `be2d3c6a52f2be1fa9b3427691b7ea939b3cdc9539f53c4b434f43f89d47a330` |
| cancel | employer | payee terima vested (204.03 XLM), sisa 490.97 XLM refund ke employer | `d347d42ff9d5eded6a646ac5826aba2ff3441d0c21edb91a3e4c7647640d9462` |

Demo kedua (via `./scripts/demo.sh`, stream 60 XLM, stream_id 3):
create `63743d1ca071a577845a20d1b369062b9ccf1da0fdb3b1ca4ee03f652b48db63` · withdraw parsial `1dd0fdb673ed7b2961e6037f66bd24bdf9345e591a1fec4bd677f7f6be5628d5` · top_up `3e1ef49e2e2e190381c0fcd49fd18beba238dbb41d6d61f9fe6e17d319f587d9` · cancel `77eeb840b38e71292a88df11b3a416ba1e490ca58039abc4bcd9adad65c52cd1`. Non-payee ditolak `NotPayee`; `get_stream` pasca-cancel: `canceled: true`, `withdrawn == vested`.

## Contract functions
- `create_stream(employer, payee, token, amount, start, end) -> stream_id` — escrow penuh, vesting linear per detik
- `withdraw(payee, stream_id, amount)` — hanya payee, maksimal vested − withdrawn
- `top_up(employer, stream_id, amount)` — tambah deposit stream aktif
- `cancel(employer, stream_id)` — hanya employer; payee langsung menerima vested-unclaimed, sisanya refund
- View: `get_stream`, `vested_of_env`, `claimable_of`
- Events: `stream_created`, `withdrawn`, `stream_canceled`, `topped_up`

## How to run
```bash
# Full demo end-to-end (create → withdraw → non-payee ditolak → top-up → cancel)
./scripts/demo.sh
# Butuh stellar-cli + identities employer/employee/intruder terfund di testnet.
# Override: PAYFLOW_CONTRACT_ID / PAYFLOW_EMPLOYER / PAYFLOW_PAYEE env vars.
```

Build & test dari source:
```bash
cd contracts/payflow
cargo test        # 9 unit test
stellar contract build   # → target/wasm32v1-none/release/payflow_contract.wasm
```

Deploy sendiri:
```bash
stellar contract deploy --wasm target/wasm32v1-none/release/payflow_contract.wasm \
  --source <YOUR_IDENTITY> --network testnet
```
(Native XLM testnet SAC: `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`.)

## Architecture (ringkas)
```
contracts/payflow/src/lib.rs   kontrak tunggal Soroban (no_std)
  ├─ storage: persistent — Stream{id, employer, payee, token, amount, withdrawn, start, end, canceled}, NextId
  ├─ escrow: create/top_up transfer token ke kontrak; withdraw/cancel transfer keluar
  ├─ vesting: linear (now-start)/(end-start) × amount, i128 checked arithmetic
  └─ auth: require_auth pada caller; payee-only withdraw, employer-only top_up/cancel
scripts/demo.sh                demo 2-akun one-command (tx hash readable)
docs/DESIGN.md, docs/BUILD-LOG.md
```

## Honesty note — apa yang belum/mock
- Semua integration di atas **live di testnet** dengan XLM nyata (bukan mock). Unit test memakai `soroban-sdk` testenv (bukan live).
- Token lain (non-native) belum diuji live — hanya XLM SAC testnet.
- Belum ada: subscription auto-renew, frontend UI, indexer/event consumer, streaming dengan token custom dariissuer eksternal.
- Stream ID 1 = smoke test tahap 1 (payee akun backup VM); demo tahap 2 memakai stream 2–3.
- Jumlah stroops: 1 XLM = 10⁷ stroops (amount `600000000` = 60 XLM).
