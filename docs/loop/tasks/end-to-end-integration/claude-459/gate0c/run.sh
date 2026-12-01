#!/usr/bin/env bash
# [claude] claude-459 Gate 0c on Wick: train kv-ptr and nokv (SHEET.md numbers), ablate the copy
# gate of kv-ptr (g = 0), score kv-ptr, nokv and kv-ptr-ablated on held-out Pool B through the
# replay (--gpu) and the client, replay a Pool A sample of each arm, and compute the SHEET.md
# section 4 verdict (the M1 digest and tok/s are measured afterwards on the M1).
# Fails closed: unequal batch orders, any GPU token, read or gate diff, any client error, or any
# client/replay difference in reply text, stop or counts stops the script before a verdict.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_459_BIN (the CUDA build),
# UOR_459_CHAT (uor-chat from this branch), UOR_459_TOKENIZER, UOR_459_F0.
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_459_BIN:?}; T=${UOR_459_TOKENIZER:?}; F0=${UOR_459_F0:?}; : "${UOR_459_CHAT:?}"
P="$HERE/data.json"
A_LIMIT=512
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
mkdir -p "$RUN"; cd "$RUN"
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv
for ARM in kv-ptr nokv; do
  echo "=== train $ARM $(date -u +%FT%TZ)"
  "$B" gate0b-train --unit claude-459 --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
    --data "$P" --tokenizer "$T" --arm "$ARM" --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
    --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --out-ckpt "$ARM.uorbfy04" --out-report "$ARM-train.json"
done
for R in kv-ptr-train.json nokv-train.json; do jq -e '.batch_order_sha256 | type == "string"' "$R" > /dev/null || { echo "$R has no batch_order_sha256" >&2; exit 4; }; done
if [[ "$(jq -r .batch_order_sha256 kv-ptr-train.json)" != "$(jq -r .batch_order_sha256 nokv-train.json)" ]]; then
  echo "BATCH ORDERS DIFFER between kv-ptr and nokv" >&2; exit 4; fi
jq -e '.copy_pointer.dim > 0' kv-ptr-train.json > /dev/null || { echo "kv-ptr trained without a copy pointer" >&2; exit 4; }
"$B" gate0b-ablate --target copy --ckpt kv-ptr.uorbfy04 --out kv-ptr-ablated.uorbfy04
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
for ARM in kv-ptr nokv kv-ptr-ablated; do
  echo "=== score $ARM $(date -u +%FT%TZ)"
  "$B" gate0b-replay --unit claude-459 --ckpt "$ARM.uorbfy04" --data "$P" --tokenizer "$T" --out "$ARM-replay.json" --gpu
  if ! jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$ARM-replay.json" > /dev/null; then
    echo "[$ARM] GPU REPLAY DIFFERS: $(jq -c .gpu "$ARM-replay.json")" >&2; exit 5; fi
  if [[ $ARM != nokv ]] && ! jq -e '.gpu.gates_checked == true' "$ARM-replay.json" > /dev/null; then
    echo "[$ARM] the GPU replay did not check the copy gate" >&2; exit 5; fi
  bash "$HERE/score.sh" "$ARM" "$ARM.uorbfy04" "$ARM-client"
  jq -c ".replies | $quad" "$ARM-client/score.json" > "$ARM-client-replies.json"
  jq -c ".conversations | $quad" "$ARM-replay.json" > "$ARM-replay-replies.json"
  if ! cmp -s "$ARM-client-replies.json" "$ARM-replay-replies.json"; then
    echo "[$ARM] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; fi
  CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
  if [[ "$(jq -c "$CK" "$ARM-client/score.json")" != "$(jq -c "$CK" "$ARM-replay.json")" ]] || ! jq -e '.fact_turns == 64' "$ARM-replay.json" > /dev/null; then
    echo "[$ARM] CLIENT AND REPLAY COUNTS DIFFER OR SPLIT IS NOT 64 TURNS" >&2; exit 7; fi
  if [[ $ARM == kv-ptr-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$ARM-replay.json" > /dev/null; then
    echo "[$ARM] THE ABLATED GATE IS NOT 0: $(jq -c .copy_gate "$ARM-replay.json")" >&2; exit 8; fi
  echo "[$ARM] client == replay (text and stop, all turns); gpu diffs 0"
done
sha256sum ./*.uorbfy04 > artifacts.sha256
jq -n --slurpfile k kv-ptr-client/score.json --slurpfile n nokv-client/score.json --slurpfile a kv-ptr-ablated-client/score.json '
  ($k[0].fact_hits) as $kv | ($n[0].fact_hits) as $no | ($a[0].fact_hits) as $ab | ($k[0].fact_pairs_both_exact) as $kp |
  {kv_ptr_fact: $kv, kv_ptr_pairs: $kp, nokv_fact: $no, kv_ptr_ablated_fact: $ab,
   rule_kv_facts: ($kv >= 32), rule_kv_pairs: ($kp >= 16), rule_nokv_below: ($no <= $kv - 20),
   rule_ablated_at_nokv: ($ab <= $no + 5), replay_diffs_wick: 0, m1_digest: "pending",
   wick_verdict: (if ($kv >= 32 and $kp >= 16 and $no <= $kv - 20 and $ab <= $no + 5) then "PASS_PENDING_M1" else "FAIL" end)}' > verdict.json
cat verdict.json
# Pool A diagnostic, after the verdict so a Pool A fault cannot withhold it (FIT round 1).
# Pool A (trained words, each seen once per epoch): the first A_LIMIT conversations, CPU, in parallel.
pids=()
for ARM in kv-ptr nokv kv-ptr-ablated; do
  "$B" gate0b-replay --unit claude-459 --split A --limit $A_LIMIT --ckpt "$ARM.uorbfy04" --data "$P" --tokenizer "$T" \
    --out "$ARM-replay-A.json" > "$ARM-replay-A.log" 2>&1 &
  pids+=($!)
done
for p in "${pids[@]}"; do wait "$p"; done
for ARM in kv-ptr nokv kv-ptr-ablated; do
  echo "[$ARM] B: $(jq -c '{fact: .fact_hits, pairs: .fact_pairs_both_exact, partner: .partner_hits, g: .copy_gate, mass: .fact_mass_q15_mean_at_fact_step, forced: .forced_fact_step}' "$ARM-replay.json")"
  echo "[$ARM] A: $(jq -c '{turns: .fact_turns, fact: .fact_hits, pairs: .fact_pairs_both_exact, g: .copy_gate, mass: .fact_mass_q15_mean_at_fact_step, forced: .forced_fact_step}' "$ARM-replay-A.json")"
done
echo "GATE0C_RUN_DONE $(date -u +%FT%TZ)"
