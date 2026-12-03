#!/usr/bin/env bash
# [claude] claude-481 on Wick: kv-ptr-adv (claude-467's architecture and flags, unchanged;
# claude-468's recipe and binary, unchanged) trained from f0 for 5,000 steps on the gate0f-data --mix v4 file, with
# snapshots at 2,000 and 3,500; the final file ablated (copy gate g = 0); every file scored with
# claude-466's nokv on P, Q and m2-fresh256 through the replay (--gpu) and the ordinary client; the
# per-wording table; the dev verdict of SHEET.md section 4. No panel is drawn or read here.
# Fails closed: another process on the GPU or too little free memory; any input off its pin; a train
# report without the route, the copy pointer, 5,000 steps or both snapshots; any GPU token, read or
# gate diff; any client error; any client/replay difference in reply text or stop; an ablated gate
# that is not 0; a set of the wrong size.
# usage: run-dev.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_468_BIN (claude-468's CUDA build,
# pinned), UOR_462_CHAT (claude-468's uor-chat), UOR_462_TOKENIZER, UOR_462_F0, UOR_481_DATA (the
# gate0f-data --mix v4 file), UOR_466_PANEL (the folder holding the m2-fresh256 inputs.json and
# labels.json), UOR_466_RUN (claude-466's run2: its nokv file).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_468_BIN:?}; T=${UOR_462_TOKENIZER:?}; F0=${UOR_462_F0:?}; : "${UOR_462_CHAT:?}"
DIALOGS=${UOR_481_DATA:?}; PANEL=${UOR_466_PANEL:?}; R466=${UOR_466_RUN:?}
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
BIN_SHA=ed3c51441ac47556013c7d3819378870fe2b2556fb7339517d9d0818bc7bca16
if [[ $BIN_SHA == __* ]]; then echo "THE BINARY PIN IS NOT SET; not starting" >&2; exit 11; fi
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
# The GPU is shared (L-005): never touch another process; refuse to start beside one.
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 16000 )); then
  echo "THE GPU IS IN USE OR LACKS 16 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B $BIN_SHA" \
            "$UOR_462_CHAT 213238951bd5bb5618c59254e4c1ca91f0c35d00a330cde5d3b64c59b99d30c5" \
            "$F0 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 0be42882ffd93a45f5d85cc05bf8aeac9584ea166958a6ee5e708c063751ba72" \
            "${DATA[P]} 71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96" \
            "${DATA[Q]} 49ba139f222e304b14e6fd5611cc681fa3db7cf1dfa9823956c36e29abdfc11f" \
            "$SCORE 1bf6cd0a62fb40152d0d87c1f4c8f68a56f5731938c4c8aab3f4c0c4306e3b74" \
            "$FRESH 4545159df79cb1a7b73f3f45285b4dd763a381246f11d4746384d47914b0388a" \
            "$WORDING b5c90e2c957c57e688fddd0f9c3ef9aae0de8b244d7924f664aaf150147961e4" \
            "$PANEL/inputs.json 1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a" \
            "$PANEL/labels.json 3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be" \
            "$R466/nokv.uorbfy04 1ed60d174542fe50b254e1940982e31ac0c3703e4edfe855c332ebab7e47e1c0"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
# The data file is the v4 mix: no acknowledgement turn, no content-word overlap between an asked fact
# and its question, at least 400 per mille contrast dialogs (the generator refuses otherwise).
jq -e '.unit == "claude-481" and .mix == "v4" and .v4_ack_turns == 0 and .v4_overlap_violations == 0 and .v4_contrast_permille >= 400 and .v4_attributes == 48 and .v4_spent_queries == 48 and (.dialogs_by_kind | (has("ack") or has("passage") or has("third")) | not)' "$DIALOGS" > /dev/null \
  || { echo "THE DATA FILE IS NOT THE v4 MIX" >&2; exit 10; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$F0" "$T" "$DIALOGS" "${DATA[P]}" "${DATA[Q]}" "$PANEL/inputs.json" "$PANEL/labels.json" \
  "$HERE/run-dev.sh" "$WORDING" "$FRESH" "$SCORE" "$B" "$UOR_462_CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# m2-fresh256 through the replay (--gpu) and the client; fails closed on any difference.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-481 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.panel == "m2-fresh256" and .arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not m2-fresh256's 256 rows" >&2; exit 7; }
  # wording.jq pairs k with k^1 by array position: the replies must be in k order.
  jq -e '[.arms.active.replies[].k] == [range(256)]' "$R" > /dev/null || { echo "[$L fresh] replies not in k order" >&2; exit 7; }
  if [[ $L == kv-ptr-adv-ablated ]] && ! jq -e '.active_reply_mean_g == 0' "$R" > /dev/null; then
    echo "[$L fresh] THE ABLATED GATE IS NOT 0" >&2; exit 8; fi
  # The exported conversations must be the panel's own turns, decoded independently of the replay.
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
  jq -s -f "$WORDING" "$R" "$L-fresh-exported-turns.json" > "$L-fresh-wording.json"
  echo "[$L fresh] client == replay on 256/256 (text and stop); gpu diffs 0"
}

echo "=== train kv-ptr-adv 5,000 steps, snapshots 2,000 and 3,500 $(date -u +%FT%TZ)"
"$B" gate0b-train --unit claude-481 --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
  --dialogs "$DIALOGS" --tokenizer "$T" --arm kv-ptr-adv --steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
  --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --kv-trunk-grad --snapshot-at 2000,3500 \
  --out-ckpt kv-ptr-adv.uorbfy04 --out-report kv-ptr-adv-train.json
jq -e '.kv_trunk_grad == true and .copy_pointer.dim > 0 and .copy_pointer.advance == true and .steps == 5000
       and ([.snapshots[].step] == [2000, 3500])' kv-ptr-adv-train.json > /dev/null \
  || { echo "kv-ptr-adv trained without the route, the advancing copy, 5,000 steps or both snapshots" >&2; exit 4; }
for s in 2000 3500; do
  cp "kv-ptr-adv.uorbfy04.step-00$s" "kv-ptr-adv-s$s.uorbfy04"
  [[ "$(sha256sum "kv-ptr-adv-s$s.uorbfy04" | cut -c1-64)" == "$(jq -r --argjson s $s '.snapshots[] | select(.step == $s) | .checkpoint_sha256' kv-ptr-adv-train.json)" ]] \
    || { echo "SNAPSHOT $s IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
done
# claude-466's nokv, byte-identical (no read): the no-read floor.
cp "$R466/nokv.uorbfy04" .
"$B" gate0b-ablate --target copy --ckpt kv-ptr-adv.uorbfy04 --out kv-ptr-adv-ablated.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256

ARMS="kv-ptr-adv-s2000 kv-ptr-adv-s3500 kv-ptr-adv kv-ptr-adv-ablated nokv"
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for A in $ARMS; do
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-481 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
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
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv

{
  for A in $ARMS; do for S in $SETS; do
    jq -c --arg a "$A" --arg s "$S" '{arm: $a, set: $s, fact_hits, fact_turns, value_copied, fact_pairs_both_exact,
      partner_hits, eos_count, digest: .replay_digest}' "$A-$S-replay.json"
  done; done
  for A in $ARMS; do
    jq -c --arg a "$A" '{arm: $a, set: "m2-fresh256", complete: .arms.active.complete,
      pairs: .arms.active.pairs_both_complete_distinct, eos: .arms.active.eos, value_in_reply: .arms.active.value_in_reply,
      no_memory_complete: .arms.no_memory.complete, role_swapped_complete: .arms.role_swapped.complete,
      decode_tok_per_s_x1000, digest: .replay_digest}' "$A-fresh-replay.json"
  done
} | jq -s . > summary.json
for A in $ARMS; do
  jq -c --arg a "$A" '{arm: $a, by_form: (group_by(.form) | map({form: .[0].form, n: (map(.n) | add),
    asked: (map(.asked) | add), other: (map(.other) | add), ack: (map(.ack) | add), neither: (map(.neither) | add)})),
    by_wording: .}' "$A-fresh-wording.json"
done | jq -s . > wording.json
# SHEET.md section 4: the dev curve against claude-468's s5000 (105 pairs, 233 complete,
# role_swapped 22, 0 acknowledgements). No panel is drawn whatever the result; the owner reads it.
jq --slurpfile w wording.json '
  def ack(a): ($w[0] | map(select(.arm == a))[0].by_form | map(.ack) | add);
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  def arms(s; f): {s2000: v("kv-ptr-adv-s2000"; s; f), s3500: v("kv-ptr-adv-s3500"; s; f),
                   s5000: v("kv-ptr-adv"; s; f), ablated: v("kv-ptr-adv-ablated"; s; f), nokv: v("nokv"; s; f)};
  arms("P"; "fact_hits") as $p | arms("Q"; "fact_hits") as $q | arms("m2-fresh256"; "complete") as $m |
  arms("m2-fresh256"; "pairs") as $mp | arms("m2-fresh256"; "no_memory_complete") as $mn |
  arms("m2-fresh256"; "role_swapped_complete") as $mr |
  {s2000: ack("kv-ptr-adv-s2000"), s3500: ack("kv-ptr-adv-s3500"), s5000: ack("kv-ptr-adv")} as $ak |
  # The trunk shortcut, seen with the read removed: imperatives the ablated file acknowledges
  # (claude-468 v2: 64/84; claude-470 v3, no ack dialogs: 0/84).
  {ablated: ($w[0] | map(select(.arm == "kv-ptr-adv-ablated"))[0].by_form | map(select(.form == "imperative"))[0].ack)} as $ab |
  if ([$p, $q, $m, $mp, $mn, $mr, $ak, $ab] | map(.[]) | all(type == "number")) then . else error("a verdict input is not a number") end |
  ($p.ablated == 0 and $q.ablated == 0 and $m.ablated == 0 and $p.nokv == 0 and $q.nokv == 0 and $m.nokv == 0) as $ctl |
  {P_exact: $p, Q_exact: $q, m2_complete: $m, m2_pairs: $mp, m2_no_memory_complete: $mn, m2_role_swapped_complete: $mr,
   m2_acknowledgements: $ak, m2_imperative_acks_ablated: $ab.ablated,
   claude_468_s5000: {pairs: 105, complete: 233, role_swapped: 22, no_memory: 0, acknowledgements: 0,
                      imperative_acks_ablated: 64},
   TRUNK_ACK_SHORTCUT_GONE: ($ab.ablated <= 5),
   CONTROLS_ZERO: $ctl,
   DEV_ABOVE_52: ($mp.s5000 >= 52 and $mn.s5000 == 0 and $mr.s5000 <= ($m.s5000 / 4) and $ctl),
   HOLDS_NEAR_468: ($mp.s5000 >= 95 and $ak.s5000 == 0 and $mn.s5000 == 0 and $mr.s5000 <= ($m.s5000 / 4) and $ctl),
   best_snapshot: ([{s: "s2000", p: $mp.s2000}, {s: "s3500", p: $mp.s3500}, {s: "s5000", p: $mp.s5000}] | max_by(.p)),
   client_equals_replay: "all scored rows", replay_diffs_wick: 0, m1_digest: "pending (laptop)"}' summary.json > verdict.json
cat verdict.json
jq -c '.[] | {arm, by_form}' wording.json
sha256sum ./*.json > reports.sha256
echo "GATE0P_DEV_DONE $(date -u +%FT%TZ)"
