#!/usr/bin/env bash
# [claude] claude-462 Gate 0d on Wick: train kv-ptr and nokv from f0 with the claude-459 recipe,
# unchanged, on this unit's data (multi-token values, varied frames); ablate the copy gate of
# kv-ptr (g = 0); score the three files on S (Gate 0c Pool B), M, W, P (claude-461) and Q (this
# unit) through the replay (--gpu) and the ordinary client; compute the SHEET.md section 4 verdict
# (the M1 digest is checked afterwards on the M1).
# Fails closed: unequal batch orders, no copy pointer, any GPU token, read or gate diff, any client
# error, any client/replay difference in reply text or stop, a set that is not 64 turns, or an
# ablated gate that is not 0 stops the script before a verdict.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_462_BIN (the CUDA build),
# UOR_462_CHAT (uor-chat from this branch), UOR_462_TOKENIZER, UOR_462_F0.
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_462_BIN:?}; T=${UOR_462_TOKENIZER:?}; F0=${UOR_462_F0:?}; : "${UOR_462_CHAT:?}"
TRAIN="$HERE/data.json"
declare -A DATA=(
  [S]="$HERE/../../claude-459/gate0c/data.json"
  [M]="$HERE/../../claude-461/gate0d/data.json"
  [W]="$HERE/../../claude-461/gate0d/data.json"
  [P]="$HERE/../../claude-461/gate0d/data.json"
  [Q]="$HERE/data.json"
)
declare -A SPLIT=([S]=B [M]=M [W]=W [P]=P [Q]=Q)
SETS="S M W P Q"
A_LIMIT=512
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
got=$(sha256sum "$F0" | cut -c1-64)
[[ $got == 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f ]] || { echo "f0 sha $got is not the pinned file" >&2; exit 2; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$F0" "$T" "$TRAIN" "${DATA[S]}" "${DATA[M]}" "$HERE/run.sh" "$HERE/score.sh" "$B" "$UOR_462_CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv
for ARM in kv-ptr nokv; do
  echo "=== train $ARM $(date -u +%FT%TZ)"
  "$B" gate0b-train --unit claude-462 --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
    --data "$TRAIN" --tokenizer "$T" --arm "$ARM" --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
    --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --out-ckpt "$ARM.uorbfy04" --out-report "$ARM-train.json"
done
for R in kv-ptr-train.json nokv-train.json; do jq -e '.batch_order_sha256 | type == "string"' "$R" > /dev/null || { echo "$R has no batch_order_sha256" >&2; exit 4; }; done
if [[ "$(jq -r .batch_order_sha256 kv-ptr-train.json)" != "$(jq -r .batch_order_sha256 nokv-train.json)" ]]; then
  echo "BATCH ORDERS DIFFER between kv-ptr and nokv" >&2; exit 4; fi
jq -e '.copy_pointer.dim > 0' kv-ptr-train.json > /dev/null || { echo "kv-ptr trained without a copy pointer" >&2; exit 4; }
"$B" gate0b-ablate --target copy --ckpt kv-ptr.uorbfy04 --out kv-ptr-ablated.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for ARM in kv-ptr nokv kv-ptr-ablated; do
  for S in $SETS; do
    echo "=== score $ARM $S $(date -u +%FT%TZ)"
    R="$ARM-$S-replay.json"
    "$B" gate0b-replay --unit claude-462 --split "${SPLIT[$S]}" --ckpt "$ARM.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    if ! jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null; then
      echo "[$ARM $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; fi
    jq -e '(.fact_hits|type) == "number" and (.value_copied|type) == "number" and (.fact_turns|type) == "number"' "$R" > /dev/null || { echo "[$ARM $S] THE REPLAY REPORT LACKS A METRIC" >&2; exit 9; }
    if [[ $ARM != nokv ]] && ! jq -e '.gpu.gates_checked == true' "$R" > /dev/null; then
      echo "[$ARM $S] the GPU replay did not check the copy gate" >&2; exit 5; fi
    bash "$HERE/score.sh" "$ARM" "$ARM.uorbfy04" "$ARM-$S-client" "${DATA[$S]}" "${SPLIT[$S]}"
    jq -c ".replies | $quad" "$ARM-$S-client/score.json" > "$ARM-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$ARM-$S-replay-replies.json"
    cmp -s "$ARM-$S-client-replies.json" "$ARM-$S-replay-replies.json" || { echo "[$ARM $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$ARM-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$ARM $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $ARM == kv-ptr-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
      echo "[$ARM $S] THE ABLATED GATE IS NOT 0: $(jq -c .copy_gate "$R")" >&2; exit 8; fi
  done
  echo "[$ARM] client == replay on $SETS (text and stop, all turns); gpu diffs 0"
done
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv
for ARM in kv-ptr nokv kv-ptr-ablated; do for S in $SETS; do
  jq -c --arg a "$ARM" --arg s "$S" '{arm: $a, set: $s, fact_hits, fact_turns, value_copied, fact_pairs_both_exact,
    partner_hits, eos_count, g_fact: .copy_gate.fact_step_mean_g, g_frame: .copy_gate.frame_step_mean_g,
    fact_mass: .fact_mass_q15_mean_at_fact_step, forced: .forced_fact_step, digest: .replay_digest}' "$ARM-$S-replay.json"
done; done | jq -s . > summary.json
# SHEET.md section 4: the verdict, from the replay numbers (equal to the client's by the checks above).
jq '
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  def lift(s; f): {kv: v("kv-ptr"; s; f), nokv: v("nokv"; s; f), ablated: v("kv-ptr-ablated"; s; f)};
  (lift("M"; "fact_hits")) as $m | (lift("W"; "fact_hits")) as $w |
  (lift("P"; "value_copied")) as $p | (lift("Q"; "value_copied")) as $q | (lift("S"; "fact_hits")) as $s |
  {M_exact: $m, W_exact: $w, P_copied: $p, Q_copied: $q, S_exact: $s,
   rule_M: ($m.kv >= 32 and $m.kv >= $m.nokv + 20),
   rule_W: ($w.kv >= 32 and $w.kv >= $w.nokv + 20),
   rule_P: ($p.kv >= 32 and $p.kv >= $p.nokv + 20),
   rule_Q: ($q.kv >= 32 and $q.kv >= $q.nokv + 20),
   rule_S: ($s.kv >= 48),
   rule_ablation: ($m.ablated <= $m.nokv + 5 and $q.ablated <= $q.nokv + 5),
   replay_diffs_wick: 0, m1_digest: "pending"}
  | .wick_verdict = (if (.rule_M and .rule_W and .rule_P and .rule_Q and .rule_S and .rule_ablation) then "PASS_PENDING_M1" else "FAIL" end)' summary.json > verdict.json
cat verdict.json
# Pool A diagnostic, after the verdict so a Pool A fault cannot withhold it: the first A_LIMIT
# training conversations, CPU, in parallel.
pids=()
for ARM in kv-ptr nokv kv-ptr-ablated; do
  "$B" gate0b-replay --unit claude-462 --split A --limit $A_LIMIT --ckpt "$ARM.uorbfy04" --data "$TRAIN" --tokenizer "$T" \
    --out "$ARM-A-replay.json" > "$ARM-A-replay.log" 2>&1 &
  pids+=($!)
done
for p in "${pids[@]}"; do wait "$p"; done
for ARM in kv-ptr nokv kv-ptr-ablated; do
  echo "[$ARM] A: $(jq -c '{turns: .fact_turns, fact: .fact_hits, copied: .value_copied, pairs: .fact_pairs_both_exact, g: .copy_gate, mass: .fact_mass_q15_mean_at_fact_step, forced: .forced_fact_step}' "$ARM-A-replay.json")"
done
sha256sum ./*.json > reports.sha256
jq -c '.[] | [.arm, .set, .fact_hits, .value_copied, .fact_pairs_both_exact, .partner_hits]' summary.json
echo "GATE0D_RUN_DONE $(date -u +%FT%TZ)"
