#!/usr/bin/env bash
# [claude] claude-458 Gate 0b on Wick: train kv and nokv (SHEET.md numbers), ablate kv, then score
# kv, nokv and kv-ablated on the held-out split through the replay (--gpu) and the client, and
# compute the SHEET.md section 4 verdict (the M1 digest is checked afterwards on the M1).
# Fails closed: unequal batch orders, any GPU token or read diff, any client error, or any
# client/replay difference in reply text or stop stops the script before a verdict is written.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_458_BIN (the CUDA build),
# UOR_458_CHAT (uor-chat from this branch), UOR_458_TOKENIZER, UOR_458_F0.
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_458_BIN:?}; T=${UOR_458_TOKENIZER:?}; F0=${UOR_458_F0:?}; : "${UOR_458_CHAT:?}"
P="$HERE/data.json"
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
mkdir -p "$RUN"; cd "$RUN"
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv
for ARM in kv nokv; do
  echo "=== train $ARM $(date -u +%FT%TZ)"
  "$B" gate0b-train --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
    --data "$P" --tokenizer "$T" --arm "$ARM" --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
    --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --out-ckpt "$ARM.uorbfy04" --out-report "$ARM-train.json"
done
for R in kv-train.json nokv-train.json; do jq -e '.batch_order_sha256 | type == "string"' "$R" > /dev/null || { echo "$R has no batch_order_sha256" >&2; exit 4; }; done
if [[ "$(jq -r .batch_order_sha256 kv-train.json)" != "$(jq -r .batch_order_sha256 nokv-train.json)" ]]; then
  echo "BATCH ORDERS DIFFER between kv and nokv" >&2; exit 4; fi
"$B" gate0b-ablate --ckpt kv.uorbfy04 --out kv-ablated.uorbfy04
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
for ARM in kv nokv kv-ablated; do
  echo "=== score $ARM $(date -u +%FT%TZ)"
  "$B" gate0b-replay --ckpt "$ARM.uorbfy04" --data "$P" --tokenizer "$T" --out "$ARM-replay.json" --gpu
  if ! jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0' "$ARM-replay.json" > /dev/null; then
    echo "[$ARM] GPU REPLAY DIFFERS: $(jq -c .gpu "$ARM-replay.json")" >&2; exit 5; fi
  bash "$HERE/score.sh" "$ARM" "$ARM.uorbfy04" "$ARM-client"
  jq -c ".replies | $quad" "$ARM-client/score.json" > "$ARM-client-replies.json"
  jq -c ".conversations | $quad" "$ARM-replay.json" > "$ARM-replay-replies.json"
  if ! cmp -s "$ARM-client-replies.json" "$ARM-replay-replies.json"; then
    echo "[$ARM] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; fi
  # The hit counting of the two scorers must agree too, and the split must be the full 64 turns.
  CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
  if [[ "$(jq -c "$CK" "$ARM-client/score.json")" != "$(jq -c "$CK" "$ARM-replay.json")" ]] || ! jq -e '.fact_turns == 64' "$ARM-replay.json" > /dev/null; then
    echo "[$ARM] CLIENT AND REPLAY COUNTS DIFFER OR SPLIT IS NOT 64 TURNS" >&2; exit 7; fi
  echo "[$ARM] client == replay (text and stop, all turns); gpu diffs 0"
done
sha256sum ./*.uorbfy04 > artifacts.sha256
jq -n --slurpfile k kv-client/score.json --slurpfile n nokv-client/score.json --slurpfile a kv-ablated-client/score.json '
  ($k[0].fact_hits) as $kv | ($n[0].fact_hits) as $no | ($a[0].fact_hits) as $ab | ($k[0].fact_pairs_both_exact) as $kp |
  {kv_fact: $kv, kv_pairs: $kp, nokv_fact: $no, kv_ablated_fact: $ab,
   rule_kv_facts: ($kv >= 32), rule_kv_pairs: ($kp >= 16), rule_nokv_below: ($no <= $kv - 20),
   rule_ablated_at_nokv: ($ab <= $no + 5), replay_diffs_wick: 0, m1_digest: "pending",
   wick_verdict: (if ($kv >= 32 and $kp >= 16 and $no <= $kv - 20 and $ab <= $no + 5) then "PASS_PENDING_M1" else "FAIL" end)}' > verdict.json
cat verdict.json
echo "GATE0B_RUN_DONE $(date -u +%FT%TZ)"
