Build log — PayFlow (Stellar Hacks Full Orbit)

## 13 Dec (prep, before window)
- Design doc finalized; tooling installed: rust 1.100.1 + wasm32 target, stellar-cli v30.0.1
- Testnet wallets funded (employer GAIZY... user-held, backup VM keypair)
- Repo skeleton created. ZERO project code written (event rule: build only inside window).

## 14-15 Dec (tahap 1 — kontrak inti)
- Implementasi kontrak streaming payroll Soroban (`contracts/payflow`, soroban-sdk 30.0.0):
  `create_stream`, `withdraw`, `top_up`, `cancel`, `get_stream`, `vested_of_env`, `claimable_of`
  — vesting linear per detik, checked arithmetic (i128 checked_mul/div), auth ketat
  (hanya employer cancel/top-up, hanya payee withdraw), event lengkap per aksi
  (StreamCreated, Withdrawn, StreamCanceled, ToppedUp).
- Cargo.toml: no_std + wasm32v1-none build via `stellar contract build`.
- Unit test: 9/9 PASS (`cargo test`) — vesting math, withdraw parsial/total,
  penolakan excess/non-payee/amount-0, cancel (payee dapat vested, employer refund),
  cancel hanya-employer, top-up, besar amount tanpa overflow.
- BUILD (WASM): target/wasm32v1-none/release/payflow_contract.wasm (~11 KB)
- DEPLOY TESTNET:
  - Contract ID: CDHYHHHR6RBDZTFBJUB3AUFXNSSJYBGK7M4BRGKFL4RT52P7K66ZFTC7
  - Deploy tx: 85ab229a1bac3b6b71adc7fbc28b9bd64e3b26946cbd18eeb0743b382757b0a6
- SMOKE TEST testnet (XLM native SAC):
  - create_stream 50 XLM, employer → employee (GBNHH...ES6WHK), 10 menit:
    tx a127533943b4803cf468dd610fc809be89ee2ec8416f727d3e0e70bf9a6c4e93 → stream_id 1
  - withdraw 5 XLM oleh payee di tengah stream:
    tx 2c0171e4dd8d3c0e2b3bf1c620b3be5f4fa335839c46d8d4f20adf323b4701f1
  - claimable_of pasca-withdraw = 208333333 (vesting berjalan benar)
- Git init + commit per fase (repo lokal, push GitHub menyusul).

## Next (tahap 2)
- Subscription auto-renew, integration test 2 akun, CLI script demo, frontend/README polish.
