#!/usr/bin/env bash
# [claude] claude-467 on Wick: kv-ptr-adv retrained from f0 on claude-466's varied-wording dialogs
# with claude-466's recipe and seed, the one change being --kv-trunk-grad (the read's query and key
# gradient reaches the trunk); ablated (copy gate g = 0); scored with claude-466's nokv file on P, Q
# and m2-fresh256 through the replay (--gpu) and the ordinary client.
# Fails closed: any input off its pin; a train report without the route or off claude-466's batch
# order; any GPU token, read or gate diff; any client error; any client/replay difference in reply
# text or stop; an ablated gate that is not 0; a set of the wrong size.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_467_BIN (CUDA build of this
# branch), UOR_462_CHAT (uor-chat of this branch), UOR_462_TOKENIZER, UOR_462_F0, UOR_466_DATA
# (the gate0f-data file), UOR_466_PANEL (the folder holding the m2-fresh256 inputs.json and
# labels.json), UOR_466_RUN (claude-466's run2 folder: its nokv file and its kv-ptr-adv scores).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_467_BIN:?}; T=${UOR_462_TOKENIZER:?}; F0=${UOR_462_F0:?}; : "${UOR_462_CHAT:?}"
DIALOGS=${UOR_466_DATA:?}; PANEL=${UOR_466_PANEL:?}; R466=${UOR_466_RUN:?}
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$E/claude-466/gate0f/fresh-client.sh"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
for pair in "$F0 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 473efa7bd2c097e51c5781c99db62be2d9a642240d6a2da73af5fb687997ff50" \
            "${DATA[P]} 71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96" \
            "${DATA[Q]} 49ba139f222e304b14e6fd5611cc681fa3db7cf1dfa9823956c36e29abdfc11f" \
            "$SCORE 1bf6cd0a62fb40152d0d87c1f4c8f68a56f5731938c4c8aab3f4c0c4306e3b74" \
            "$FRESH 4545159df79cb1a7b73f3f45285b4dd763a381246f11d4746384d47914b0388a" \
            "$PANEL/inputs.json 1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a" \
            "$PANEL/labels.json 3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be" \
            "$R466/nokv.uorbfy04 1ed60d174542fe50b254e1940982e31ac0c3703e4edfe855c332ebab7e47e1c0" \
            "$R466/kv-ptr-adv.uorbfy04 caffef346a3b385a1e780cb4f6deebc6137d82d01ce45c1075e368920d64b8cc" \
            "$R466/kv-ptr-adv-fresh-replay.json c7cc261c3250a3d614c502d7aae00399fed95e9c2906ce4261cdad884f90a1ab" \
            "$R466/kv-ptr-adv-P-replay.json 293b62742c2c7e8fa6009c322c7369a58c9a3e769fe87afb1bddccb3fd955200" \
            "$R466/kv-ptr-adv-Q-replay.json d0364793c60239462b756b68a9eb92b7a9561d0102cc9c3670619e34bb8d12b6"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$F0" "$T" "$DIALOGS" "${DATA[P]}" "${DATA[Q]}" "$PANEL/inputs.json" "$PANEL/labels.json" \
  "$HERE/run.sh" "$FRESH" "$SCORE" "$B" "$UOR_462_CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# m2-fresh256 through the replay (--gpu) and the client; fails closed on any difference.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-467 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not 256 rows" >&2; exit 7; }
  # The exported conversations must be the panel's own turns, decoded independently of the replay
  # from inputs.json's token ids (claude-466's check, unchanged).
  jq -cS --slurpfile tk "$T" '($tk[0].model.vocab | to_entries | map({key: (.value|tostring), value: .key}) | from_entries) as $v
    | def dec: map($v[tostring]) | join("") | gsub("Ġ"; " ") | ltrimstr(" ");
    [(.cases // .)[] | [(.segments[] | select(.kind == "Context") | {role: "user", content: (.token_ids | dec)}), {role: "user", content: (.query_ids | dec)}]]' \
    "$PANEL/inputs.json" > "$L-fresh-panel-turns.json"
  for k in $(seq 0 255); do jq -c . "$(printf '%s/%03d.json' "$L-fresh-conv" "$k")"; done | jq -cSs . > "$L-fresh-exported-turns.json"
  cmp -s "$L-fresh-panel-turns.json" "$L-fresh-exported-turns.json" \
    || { echo "[$L fresh] THE EXPORTED CONVERSATIONS ARE NOT THE PANEL'S TURNS" >&2; exit 7; }
  bash "$FRESH" "$C" "$L-fresh-conv" "$L-fresh-client"
  jq -c '[.[] | [.k, .reply, .stop]]' "$L-fresh-client/replies.json" > "$L-fresh-client-replies.json"
  jq -c '[.arms.active.replies[] | [.k, .reply, .stop]]' "$R" > "$L-fresh-replay-replies.json"
  cmp -s "$L-fresh-client-replies.json" "$L-fresh-replay-replies.json" \
    || { echo "[$L fresh] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
  echo "[$L fresh] client == replay on 256/256 (text and stop); gpu diffs 0"
}

echo "=== train kv-ptr-adv with --kv-trunk-grad $(date -u +%FT%TZ)"
"$B" gate0b-train --unit claude-467 --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
  --dialogs "$DIALOGS" --tokenizer "$T" --arm kv-ptr-adv --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
  --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --kv-trunk-grad \
  --out-ckpt kv-ptr-adv.uorbfy04 --out-report kv-ptr-adv-train.json
jq -e '.kv_trunk_grad == true and .copy_pointer.dim > 0 and .copy_pointer.advance == true and .steps == 2000' kv-ptr-adv-train.json > /dev/null \
  || { echo "kv-ptr-adv trained without the route or the advancing copy" >&2; exit 4; }
# claude-466's nokv, byte-identical (the route cannot touch an arm without the read); its train
# report must name the file and share this arm's batch order.
cp "$R466/nokv.uorbfy04" "$R466/nokv-train.json" .
[[ "$(sha256sum nokv.uorbfy04 | cut -c1-64)" == "$(jq -r .checkpoint_sha256 nokv-train.json)" ]] \
  || { echo "REUSED nokv IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
[[ "$(jq -r .batch_order_sha256 kv-ptr-adv-train.json)" == "$(jq -r .batch_order_sha256 nokv-train.json)" ]] \
  || { echo "THE ARMS TRAINED ON DIFFERENT BATCH ORDERS" >&2; exit 4; }
"$B" gate0b-ablate --target copy --ckpt kv-ptr-adv.uorbfy04 --out kv-ptr-adv-ablated.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256

quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for A in kv-ptr-adv kv-ptr-adv-ablated nokv; do
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-467 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and (.gpu.gates_checked == true or $nogate)' --argjson nogate "$([[ $A == nokv ]] && echo true || echo false)" "$R" > /dev/null \
      || { echo "[$A $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
    bash "$SCORE" "$A" "$A.uorbfy04" "$A-$S-client" "${DATA[$S]}" "$S"
    jq -c ".replies | $quad" "$A-$S-client/score.json" > "$A-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$A-$S-replay-replies.json"
    cmp -s "$A-$S-client-replies.json" "$A-$S-replay-replies.json" || { echo "[$A $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$A-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$A $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $A == kv-ptr-adv-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
      echo "[$A $S] THE ABLATED GATE IS NOT 0: $(jq -c .copy_gate "$R")" >&2; exit 8; fi
  done
  fresh "$A" "$A.uorbfy04"
done
cp "$R466/kv-ptr-adv-fresh-replay.json" c466-kv-ptr-adv-fresh-replay.json
for S in $SETS; do cp "$R466/kv-ptr-adv-$S-replay.json" "c466-kv-ptr-adv-$S-replay.json"; done
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv

{
  for A in c466-kv-ptr-adv kv-ptr-adv kv-ptr-adv-ablated nokv; do for S in $SETS; do
    jq -c --arg a "$A" --arg s "$S" '{arm: $a, set: $s, fact_hits, fact_turns, value_copied, fact_pairs_both_exact,
      partner_hits, eos_count, digest: .replay_digest}' "$A-$S-replay.json"
  done; done
  for A in c466-kv-ptr-adv kv-ptr-adv kv-ptr-adv-ablated nokv; do
    jq -c --arg a "$A" '{arm: $a, set: "m2-fresh256", complete: .arms.active.complete,
      pairs: .arms.active.pairs_both_complete_distinct, eos: .arms.active.eos, value_in_reply: .arms.active.value_in_reply,
      no_memory_complete: .arms.no_memory.complete, role_swapped_complete: .arms.role_swapped.complete,
      decode_tok_per_s_x1000, digest: .replay_digest}' "$A-fresh-replay.json"
  done
} | jq -s . > summary.json
# SHEET.md section 4.
jq '
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  def arms(s; f): {before_c466: v("c466-kv-ptr-adv"; s; f), adv: v("kv-ptr-adv"; s; f), ablated: v("kv-ptr-adv-ablated"; s; f), nokv: v("nokv"; s; f)};
  arms("P"; "fact_hits") as $p | arms("Q"; "fact_hits") as $q | arms("m2-fresh256"; "complete") as $m |
  arms("m2-fresh256"; "pairs") as $mp | arms("m2-fresh256"; "no_memory_complete") as $mn |
  arms("m2-fresh256"; "role_swapped_complete") as $mr |
  if ([$p, $q, $m, $mp, $mn, $mr] | map(.[]) | all(type == "number")) then . else error("a verdict input is not a number") end |
  {P_exact: $p, Q_exact: $q, m2_complete: $m, m2_pairs: $mp, m2_no_memory_complete: $mn, m2_role_swapped_complete: $mr,
   ablation_drop: {P: ($p.adv - $p.ablated), Q: ($q.adv - $q.ablated), m2: ($m.adv - $m.ablated), m2_pairs: ($mp.adv - $mp.ablated)},
   role_drop: {adv: ($m.adv - $mr.adv), before_c466: ($m.before_c466 - $mr.before_c466)},
   SELECTS: ($mp.adv >= 13 and ($m.adv - $mr.adv) >= 20 and ($mp.adv - $mp.ablated) >= 13),
   M2_bar_52_pairs: ($mp.adv >= 52),
   NEAR_ZERO_run_separation_diagnostic: ($mp.adv <= 6),
   H1_prose: (($p.adv >= 16 and $p.adv - $p.ablated >= 8) or ($q.adv >= 16 and $q.adv - $q.ablated >= 8)),
   client_equals_replay: "all scored rows", replay_diffs_wick: 0, m1_digest: "pending"}' summary.json > verdict.json
cat verdict.json
sha256sum ./*.json > reports.sha256
echo "GATE0G_RUN_DONE $(date -u +%FT%TZ)"
