# Stellar Hacks Full Orbit — "PayFlow" (working title: streaming payroll/subscription on Soroban)
# STATUS: DESIGN PREP ONLY — build window dibuka 14 Des; build real 20-29 Des (setelah Fireworks).
# Wallet utama signing: GAIZYZYAQUDAA4BU4LXX5VUIPGMVBY23IR2MMQWDNJA5O2BTNQ4T6LNF (/root/stellar-user-key.sec)
# Wallet cadangan: GAONQWLCV4AEC3DPB4IUI2QUP4ZBSXD4CHTFZLN52HIIXYQFEKULI5UK (/root/stellar-hack-keypair.txt)

## 1. One-liner
PayFlow: kontrak Soroban untuk payroll & subscription berbasis streaming — pemberi kerja deposit USDC-testnet, karyawan menerima gaji yang mengalir per detik dan bisa ditarik kapan saja (mirip Sablier/Streamflow, versi Stellar).

## 2. Target user (concrete)
Freelancer & remote worker di negara dengan infrastruktur payroll lemah (contoh: Indonesia) yang dibayar per-projek oleh klien luar negeri — mereka menunggu mingguan/bulanan dan sering telat dibayar. PayFlow membuat pembayaran mengalir per detik & dapat ditarik kapan pun.

## 3. MVP flow (end-to-end, minimal)
1. Employer membuat stream: token + total amount + start/end time + payee
2. Kontrak menghitung allowance yang sudah mengalir: `vested = amount * (now - start) / (end - start)`
3. Payee memanggil `withdraw(amount≤vested)` — dana langsung terkirim
4. Employer bisa `cancel` (payee tetap mendapat vested yang sudah terbentuk)
5. Demo: 2 akun (employer = wallet user, employee = VM keypair), stream 10 menit, withdraw live di tengah stream

## 4. Differentiators (Innovation 25 / Market fit 25)
- Fitur "subscription mode": stream yang otomatis diperpanjang (dari deposit employer) — langganan konten/SaaS di Stellar
- Multi-token: USDC + XLM (SAC) — swap in-contract opsional kalau waktu cukup
- Event/audit trail lengkap (emit event per action) — code quality 20

## 5. Stack
- Rust + soroban-sdk v30 (harus match dengan stellar-cli v30)
- stellar-cli untuk build/deploy; cargo test sandbox (ramah VM 2 core)
- Testnet faucet friendbot; token: USDC-testnet via asset issue sendiri atau SAC XLM
- Frontend minimal: halaman statis + stellar-sdk JS (opsional — CLI demo cukup untuk juri, juding "working product" = jalan)

## 6. Build plan (20-29 Des; Fireworks dulu 14-20 Des)
- D20: scaffold `stellar contract init`, hello world deploy ke testnet, repo publik + build log
- D21: stream store + data structures + unit test
- D22-23: vested math + withdraw + cancel + edge cases (start di masa depan, overflow, amount 0)
- D24: subscription auto-renew + events
- D25: integration test di testnet dengan 2 akun; CLI script demo
- D26: README "How to run" + contract ID/tx hash + video demo singkat (opsional tapi kuat)
- D27-28: polish + code review sendiri
- D29: submit di DoraHacks SEBELUM 29 Des 20:00 UTC (30 Des 03:00 WIB)

## 7. Judging checklist (Working 30 / Innovation 25 / Market fit 25 / Code 20)
[ ] Kontrak terdeploy & ada contract ID + tx hash di README
[ ] Juri bisa menjalankan: langkah reproducible di repo
[ ] Unit + integration test lulus
[ ] Event lengkap + komentar kode rapi
[ ] Demo video singkat menunjukkan withdraw live
[ ] Submit DoraHacks + repo publik + akun DoraHacks user

## 8. Risks
- Rust compile berat di VM 2 core → gunakan cargo test sandbox (in-memory, cepat), batasi dependencies
- Bentrok Fireworks (14-20) → build Stellar mulai 20 Des setelah submission Fireworks dijalankan
- Token USDC testnet perlu setup asset — fallback: pakai XLM SAC bila USDC testnet ribet
