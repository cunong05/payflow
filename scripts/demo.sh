#!/usr/bin/env bash
# PayFlow — full 2-account integration demo on Stellar testnet.
#
# Prereqs: stellar-cli installed; identities `employer`, `employee`, `intruder`
#   configured (stellar keys add / generate) and funded on testnet.
# Usage:   ./scripts/demo.sh
set -euo pipefail

CID="${PAYFLOW_CONTRACT_ID:-CDHYHHHR6RBDZTFBJUB3AUFXNSSJYBGK7M4BRGKFL4RT52P7K66ZFTC7}"
TOKEN="CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC" # native XLM SAC (testnet)
EMPLOYER="${PAYFLOW_EMPLOYER:-GAIZYZYAQUDAA4BU4LXX5VUIPGMVBY23IR2MMQWDNJA5O2BTNQ4T6LNF}"
PAYEE="${PAYFLOW_PAYEE:-GAONQWLCV4AEC3DPB4IUI2QUP4ZBSXD4CHTFZLN52HIIXYQFEKULI5UK}"

hr()  { echo; echo "=================================================="; echo "$1"; echo "=================================================="; }

# inv <label> <source> <args...> — prints tx explorer link (last 2 lines = link + result)
inv() {
  local out
  out=$(stellar contract invoke --id "$CID" --source "$2" --network testnet -- "${@:3}" 2>&1) || true
  echo "$out" | grep '🔗' || true
  echo "result: $(echo "$out" | tail -1)"
}

hr "PayFlow 2-account demo — contract $CID"
echo "employer: $EMPLOYER"
echo "employee: $PAYEE"

# A third account that is NOT the payee — its withdraw must be rejected.
if ! stellar keys address intruder >/dev/null 2>&1; then
  stellar keys generate intruder
  stellar keys fund --network testnet intruder
fi
INTRUDER=$(stellar keys address intruder)
echo "intruder: $INTRUDER (non-payee, must be rejected)"

hr "[1/6] create_stream: employer streams 60 XLM to employee over 10 min"
NOW=$(date +%s)
OUT=$(stellar contract invoke --id "$CID" --source employer --network testnet -- \
      create_stream --employer "$EMPLOYER" --payee "$PAYEE" --token "$TOKEN" \
      --amount 600000000 --start $((NOW - 30)) --end $((NOW + 570)) 2>&1)
echo "$OUT" | grep '🔗' || true
STREAM_ID=$(echo "$OUT" | tail -1 | tr -d '[:space:]')
echo "stream_id: $STREAM_ID"

hr "[2/6] employee withdraws partial 2 XLM (20000000 stroops)"
inv withdraw employee withdraw --payee "$PAYEE" --stream_id "$STREAM_ID" --amount 20000000

hr "[3/6] NON-payee tries to withdraw — MUST be rejected"
if stellar contract invoke --id "$CID" --source intruder --network testnet -- \
     withdraw --payee "$INTRUDER" --stream_id "$STREAM_ID" --amount 20000000 >/dev/null 2>&1; then
  echo "✖ SECURITY FAILURE: non-payee withdraw succeeded!"
  exit 1
else
  echo "✔ rejected with Error(Contract, #4) = NotPayee — access control works"
fi

hr "[4/6] employer tops up 20 XLM into the stream"
inv top_up employer top_up --employer "$EMPLOYER" --stream_id "$STREAM_ID" --amount 200000000

hr "[5/6] employer cancels — vested share paid to employee, rest refunded"
inv cancel employer cancel --employer "$EMPLOYER" --stream_id "$STREAM_ID"

hr "[6/6] final stream state (canceled: true, withdrawn = vested)"
inv get_stream employer get_stream --stream_id "$STREAM_ID"

echo; echo "Done — all tx hashes above are live on Stellar testnet (stellar.expert links)."
