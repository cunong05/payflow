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

## 14-15 Dec (tahap 2 — integration 2-akun live + demo)
- Identities stellar-cli: employer (GAIZY…), employee (GAONQ…), intruder (baru, friendbot-funded).
- INTEGRATION TEST 2-akun di kontrak LIVE, stream_id 2 (600 XLM, 10 menit):
  - create_stream tx 57e4481fbada3df9be71b3aed10fb3c1d2497d47428f8cd29b67829d0b19f3d4
  - withdraw parsial 5 XLM oleh payee tx 2f299d3bc464c5ff70441e1179c47cb900e9ba535d04c8c44901a3fe555ca897
  - withdraw oleh non-payee → DITOLAK Error(Contract, #4) NotPayee (simulasi gagal, tx tidak dikirim) ✔
  - top_up 100 XLM tx be2d3c6a52f2be1fa9b3427691b7ea939b3cdc9539f53c4b434f43f89d47a330
  - cancel tx d347d42ff9d5eded6a646ac5826aba2ff3441d0c21edb91a3e4c7647640d9462 — payee terima vested-unclaimed 204.03 XLM, employer refund 490.97 XLM; get_stream: canceled=true, withdrawn=vested=2090277777
  - Verifikasi saldo: employer −209.03 XLM net, payee +~209 XLM ✔
- scripts/demo.sh: demo one-command end-to-end; dijalankan sukses (stream_id 3, 60 XLM):
  create 63743d1ca071a577845a20d1b369062b9ccf1da0fdb3b1ca4ee03f652b48db63 ·
  withdraw 1dd0fdb673ed7b2961e6037f66bd24bdf9345e591a1fec4bd677f7f6be5628d5 ·
  top_up 3e1ef49e2e2e190381c0fcd49fd18beba238dbb41d6d61f9fe6e17d319f587d9 ·
  cancel 77eeb840b38e71292a88df11b3a416ba1e490ca58039abc4bcd9adad65c52cd1 ·
  non-payee ditolak NotPayee ✔
- README final (what/who/how-run/architecture/contract+honesty note). cargo test tetap 9/9.
