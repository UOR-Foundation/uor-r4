#!/usr/bin/env bash
# [claude] claude-464 Gate 0e on Wick: train kv-ptr-adv (the copy pointer with the advancing copy,
# claude-463) from f0 with claude-462's data and recipe, unchanged; ablate its copy gate (g = 0);
# score both files on S, M, W, P and Q through the replay (--gpu) and the ordinary client; compare
# with claude-462's kv-ptr and nokv, whose held-out sets are byte-identical.
# Fails closed: a batch order unequal to claude-462's kv-ptr, a file without the advance flag, any
# GPU token, read or gate diff, any client error, any client/replay difference, a set that is not
# 64 turns, a report lacking a metric, or an ablated gate that is not 0 stops it before a verdict.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_464_BIN (the CUDA build of this
# branch), UOR_462_CHAT (uor-chat of this branch; claude-462's score.sh reads it), UOR_462_TOKENIZER,
# UOR_462_F0.
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_464_BIN:?}; T=${UOR_462_TOKENIZER:?}; F0=${UOR_462_F0:?}; : "${UOR_462_CHAT:?}"
C462="$HERE/../../claude-462"
TRAIN="$C462/gate0e/data.json"
SCORE="$C462/gate0e/score.sh"
declare -A DATA=(
  [S]="$HERE/../../claude-459/gate0c/data.json"
  [M]="$HERE/../../claude-461/gate0d/data.json"
  [W]="$HERE/../../claude-461/gate0d/data.json"
  [P]="$HERE/../../claude-461/gate0d/data.json"
  [Q]="$C462/gate0e/data.json"
)
declare -A SPLIT=([S]=B [M]=M [W]=W [P]=P [Q]=Q)
SETS="S M W P Q"
BATCH_ORDER_462=44e3bb66d7513f57aa5739e1c73828164867458b240bcf008070271054531386
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
got=$(sha256sum "$F0" | cut -c1-64)
[[ $got == 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f ]] || { echo "f0 sha $got is not the pinned file" >&2; exit 2; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$F0" "$T" "$TRAIN" "${DATA[S]}" "${DATA[M]}" "$HERE/run.sh" "$SCORE" "$B" "$UOR_462_CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv
# FIT fixes (claude-464 review): pin the reused claude-462 controls to this binary before training.
# (a) The reused inputs hash equal to claude-462's (its inputs.sha256: tokenizer, training data,
#     S data, M/W/P data, score.sh).
for pair in "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$TRAIN 49ba139f222e304b14e6fd5611cc681fa3db7cf1dfa9823956c36e29abdfc11f" \
            "${DATA[S]} e294e630e655c69be32b6bf094255550651f25fbbdfde3e47abee20bec7f5e5d" \
            "${DATA[M]} 71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96" \
            "$SCORE 1bf6cd0a62fb40152d0d87c1f4c8f68a56f5731938c4c8aab3f4c0c4306e3b74" \
            "$C462/evidence/run1/summary.json 2c0e052ae37b3fc704d877590990f47af366f7c9b19258fb1d460232f839a392"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT DIFFERS FROM claude-462: $f" >&2; exit 10; }
done
# (b) claude-462's kv-ptr and nokv files, replayed with this binary on every set, reproduce their
#     claude-462 digest, fact_hits and value_copied, with 0 GPU diffs.
R462=${UOR_462_RUN:?set UOR_462_RUN to the claude-462 run directory on Wick}
declare -A PIN=([kv-ptr]=edd9c88e48247db7f00c36991251ccf6ac0a4835475ef035af3ba268fe90e3bf [nokv]=0885199bf4137e8fe62936cbc25fb0ef310eaad7d3cf8fb1fccdb1e23a22778d)
mkdir -p controls
for A in kv-ptr nokv; do
  [[ "$(sha256sum "$R462/$A.uorbfy04" | cut -c1-64)" == "${PIN[$A]}" ]] || { echo "claude-462 $A file is not the pinned one" >&2; exit 10; }
  for S in $SETS; do
    R="controls/$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-464 --split "${SPLIT[$S]}" --ckpt "$R462/$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null || { echo "[control $A $S] GPU REPLAY DIFFERS" >&2; exit 10; }
    got=$(jq -c '[.replay_digest, .fact_hits, .value_copied]' "$R")
    want=$(jq -c --arg a "$A" --arg s "$S" 'map(select(.arm == $a and .set == $s))[0] | [.digest, .fact_hits, .value_copied]' "$C462/evidence/run1/summary.json")
    [[ "$got" == "$want" && "$want" != "null" ]] || { echo "[control $A $S] THIS BINARY DOES NOT REPRODUCE claude-462: got $got, want $want" >&2; exit 10; }
  done
done
echo "controls: claude-462 kv-ptr and nokv reproduced on $SETS by this binary"
ARM=kv-ptr-adv
echo "=== train $ARM $(date -u +%FT%TZ)"
"$B" gate0b-train --unit claude-464 --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
  --data "$TRAIN" --tokenizer "$T" --arm "$ARM" --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
  --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --out-ckpt "$ARM.uorbfy04" --out-report "$ARM-train.json"
[[ "$(jq -r .batch_order_sha256 "$ARM-train.json")" == "$BATCH_ORDER_462" ]] || { echo "BATCH ORDER DIFFERS from claude-462's kv-ptr" >&2; exit 4; }
jq -e '.copy_pointer.dim > 0 and .copy_pointer.advance == true' "$ARM-train.json" > /dev/null || { echo "$ARM trained without the advancing copy" >&2; exit 4; }
"$B" gate0b-ablate --target copy --ckpt "$ARM.uorbfy04" --out "$ARM-ablated.uorbfy04"
sha256sum ./*.uorbfy04 > artifacts.sha256
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for A in "$ARM" "$ARM-ablated"; do
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-464 --split "${SPLIT[$S]}" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    if ! jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and .gpu.gates_checked == true' "$R" > /dev/null; then
      echo "[$A $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; fi
    jq -e '(.fact_hits|type) == "number" and (.value_copied|type) == "number" and (.fact_turns|type) == "number"' "$R" > /dev/null || { echo "[$A $S] THE REPLAY REPORT LACKS A METRIC" >&2; exit 9; }
    jq -e '.copy_pointer.advance == true' "$R" > /dev/null || { echo "[$A $S] the scored file lacks the advance flag" >&2; exit 4; }
    bash "$SCORE" "$A" "$A.uorbfy04" "$A-$S-client" "${DATA[$S]}" "${SPLIT[$S]}"
    jq -c ".replies | $quad" "$A-$S-client/score.json" > "$A-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$A-$S-replay-replies.json"
    cmp -s "$A-$S-client-replies.json" "$A-$S-replay-replies.json" || { echo "[$A $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$A-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$A $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $A == "$ARM-ablated" ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
      echo "[$A $S] THE ABLATED GATE IS NOT 0: $(jq -c .copy_gate "$R")" >&2; exit 8; fi
  done
  echo "[$A] client == replay on $SETS (text and stop, all turns); gpu diffs 0"
done
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv
for A in "$ARM" "$ARM-ablated"; do for S in $SETS; do
  jq -c --arg a "$A" --arg s "$S" '{arm: $a, set: $s, fact_hits, fact_turns, value_copied, fact_pairs_both_exact,
    partner_hits, eos_count, g_fact: .copy_gate.fact_step_mean_g, g_frame: .copy_gate.frame_step_mean_g,
    fact_mass: .fact_mass_q15_mean_at_fact_step, forced: .forced_fact_step, digest: .replay_digest}' "$A-$S-replay.json"
done; done | jq -s . > summary.json
# SHEET.md section 4: the verdict. claude-462's summary gives kv-ptr and nokv on the same sets.
jq --slurpfile c462 "$C462/evidence/run1/summary.json" '
  def v(rows; a; s; f): (rows | map(select(.arm == a and .set == s))[0])[f];
  def lift(s; f): {adv: v(.; "kv-ptr-adv"; s; f), ablated: v(.; "kv-ptr-adv-ablated"; s; f),
                   kv_ptr_462: v($c462[0]; "kv-ptr"; s; f), nokv_462: v($c462[0]; "nokv"; s; f)};
  (lift("M"; "fact_hits")) as $m | (lift("W"; "fact_hits")) as $w |
  (lift("P"; "value_copied")) as $p | (lift("Q"; "value_copied")) as $q | (lift("S"; "fact_hits")) as $s |
  if ([$m, $w, $p, $q, $s] | map(.[]) | all(type == "number")) then . else error("a verdict input is not a number") end |
  (lift("M"; "value_copied")) as $mc |
  {M_exact: $m, W_exact: $w, P_copied: $p, Q_copied: $q, S_exact: $s,
   rule_M: ($m.adv >= 32 and $m.adv >= $m.kv_ptr_462 + 10),
   rule_W: ($w.adv >= 20 and $w.adv >= $w.kv_ptr_462 + 10),
   rule_S: ($s.adv >= 36),
   rule_ablation: ($m.ablated <= $m.nokv_462 + 5 and $q.ablated <= $q.nokv_462 + 5),
   R2_runon_margin: ($mc.adv - $m.adv), R2_supported: (($mc.adv - $m.adv) >= 8),
   replay_diffs_wick: 0, m1_digest: "pending"}
  | .wick_verdict = (if (.rule_M and .rule_W and .rule_S and .rule_ablation) then "PASS_PENDING_M1" else "FAIL" end)' summary.json > verdict.json
cat verdict.json
sha256sum ./*.json > reports.sha256
jq -c '.[] | [.arm, .set, .fact_hits, .value_copied, .fact_pairs_both_exact, .partner_hits]' summary.json
echo "GATE0E_RUN_DONE $(date -u +%FT%TZ)"
