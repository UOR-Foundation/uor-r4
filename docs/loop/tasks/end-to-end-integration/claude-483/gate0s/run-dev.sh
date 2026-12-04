#!/usr/bin/env bash
# [claude] claude-483 on Wick: claude-468's s5000 (kv-ptr-adv, its trained read kept with --resume-kv) trained on
# for 200 steps on claude-477's gate0f-data --mix v2-noack file (no acknowledgement turn; passages kept) at
# --lr-q8 1024 (in SFT mode a flat 256: half claude-482's peak 512, and claude-468's own last rate), snapshots at
# 25, 50, 100 and 150, the final file at 200. Every snapshot is also ablated (copy gate g = 0). Every file is scored
# with claude-466's nokv on P, Q and m2-fresh256 through the replay (--gpu) and the ordinary client, then the
# per-wording table and the dev flags of SHEET.md section 4. No panel is drawn or read here.
# The binary is claude-482's (claude-468's source tree 8ec7cf27 plus claude-482/build/resume-kv-on-8ec7cf27.patch),
# unchanged. Before training it must replay claude-468's s5000 to claude-468's recorded digests on P, Q and
# m2-fresh256 (the instrument check).
# Fails closed on:
#   - another process on the GPU, or too little free memory;
#   - any input off its pin;
#   - an instrument digest off claude-468's;
#   - a train report without the resume parity, the route, the copy pointer, 200 steps, the flat rate or all four
#     snapshots;
#   - any GPU token, read or gate diff;
#   - any client error, or any client/replay difference in reply text or stop;
#   - an ablated gate that is not 0;
#   - a set of the wrong size.
# usage: run-dev.sh RUN_DIR   (refuses an existing RUN_DIR).
# Needs:
#   UOR_482_BIN        claude-482's CUDA build, pinned
#   UOR_462_CHAT       claude-468's uor-chat
#   UOR_462_TOKENIZER
#   UOR_468_S5000      the base
#   UOR_477_DATA       claude-477's v2-noack file
#   UOR_466_PANEL      the folder holding the m2-fresh256 inputs.json and labels.json
#   UOR_466_RUN        claude-466's run2: its nokv file
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_482_BIN:?}; T=${UOR_462_TOKENIZER:?}; BASE=${UOR_468_S5000:?}; : "${UOR_462_CHAT:?}"
DIALOGS=${UOR_477_DATA:?}; PANEL=${UOR_466_PANEL:?}; R466=${UOR_466_RUN:?}
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
SNAPS="25 50 100 150"   # the final file is step 200
SNAMES="s25 s50 s100 s150 s200"
BIN_SHA=56575a693067fc5db291612cb27f7de0563ebb7bffad368e6ce51dae26804a96
BASE_SHA=2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d
# claude-468's own replay digests of its s5000 (claude-468/evidence/run1/summary.json).
declare -A D468=([P]=5d889eb949e62001598d3f0c4e8290d5f1a1a23677992b82e30110308b712772
                 [Q]=223ef89db3c3a62c96de3d494c1797081348fc8160df02c266bc4c8bd99d7e7a
                 [fresh]=82387a4cb63fc3f2d19b8114d629ae6df0ccbc71336cedcc2b0a24b231b48966)
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
# The GPU is shared (L-005): never touch another process; refuse to start beside one.
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 16000 )); then
  echo "THE GPU IS IN USE OR LACKS 16 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B $BIN_SHA" \
            "$UOR_462_CHAT 213238951bd5bb5618c59254e4c1ca91f0c35d00a330cde5d3b64c59b99d30c5" \
            "$BASE $BASE_SHA" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 0a3fdf87c1e7af60a63f6bbcc09073727e40926945da8e0a31aa97459ebe65fe" \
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
# The data file is claude-477's v2-noack mix with no acknowledgement turn (claude-477's own check).
jq -e '.unit == "claude-477" and .mix == "v2-noack" and .v2_noack_ack_turns == 0 and (.dialogs_by_kind | has("ack") | not)' "$DIALOGS" > /dev/null \
  || { echo "THE DATA FILE IS NOT THE v2-noack MIX WITHOUT ACKNOWLEDGEMENTS" >&2; exit 10; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$BASE" "$T" "$DIALOGS" "${DATA[P]}" "${DATA[Q]}" "$PANEL/inputs.json" "$PANEL/labels.json" \
  "$HERE/run-dev.sh" "$WORDING" "$FRESH" "$SCORE" "$B" "$UOR_462_CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# Instrument: the binary replays claude-468's s5000 to claude-468's own recorded digests.
echo "=== instrument: replay claude-468 s5000 $(date -u +%FT%TZ)"
for S in $SETS; do
  "$B" gate0b-replay --unit claude-483 --split "$S" --ckpt "$BASE" --data "${DATA[$S]}" --tokenizer "$T" --out "base468-$S-replay.json" --gpu
  [[ "$(jq -r .replay_digest "base468-$S-replay.json")" == "${D468[$S]}" ]] \
    || { echo "INSTRUMENT: claude-468 s5000 on $S REPLAYS TO $(jq -r .replay_digest "base468-$S-replay.json"), NOT claude-468's ${D468[$S]}" >&2; exit 12; }
done
"$B" fresh256-replay --unit claude-483 --ckpt "$BASE" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
  --tokenizer "$T" --out base468-fresh-replay.json --conv-dir base468-fresh-conv --gpu
[[ "$(jq -r .replay_digest base468-fresh-replay.json)" == "${D468[fresh]}" ]] \
  || { echo "INSTRUMENT: claude-468 s5000 on m2-fresh256 REPLAYS TO $(jq -r .replay_digest base468-fresh-replay.json), NOT claude-468's ${D468[fresh]}" >&2; exit 12; }
echo "instrument: the binary replays claude-468 s5000 to claude-468's digests on P, Q and m2-fresh256"

# m2-fresh256 through the replay (--gpu) and the client; fails closed on any difference.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-483 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.panel == "m2-fresh256" and .arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not m2-fresh256's 256 rows" >&2; exit 7; }
  jq -e '[.arms.active.replies[].k] == [range(256)]' "$R" > /dev/null || { echo "[$L fresh] replies not in k order" >&2; exit 7; }
  if [[ $L == *-ablated ]] && ! jq -e '.active_reply_mean_g == 0' "$R" > /dev/null; then
    echo "[$L fresh] THE ABLATED GATE IS NOT 0" >&2; exit 8; fi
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

echo "=== train: claude-468 s5000 resumed, 200 steps, lr-q8 1024, snapshots 25, 50, 100, 150 $(date -u +%FT%TZ)"
"$B" gate0b-train --unit claude-483 --base "$BASE" --base-sha256 "$BASE_SHA" --resume-kv \
  --dialogs "$DIALOGS" --tokenizer "$T" --arm kv-ptr-adv --steps 200 --batch 32 --lr-q8 1024 --sft-eos-shift 2 \
  --wd-shift 20 --eps 16 --seed 20261130 --kv-trunk-grad --snapshot-at 25,50,100,150 \
  --out-ckpt kv-ptr-adv.uorbfy04 --out-report kv-ptr-adv-train.json
# The rate is flat: every curve entry is at 256 (SHEET.md section 3).
jq -e --arg b "$BASE_SHA" '.resume_kv.gpu_parity_0_diff == true and .resume_kv.base_sha256 == $b and .kv_trunk_grad == true
       and .copy_pointer.dim > 0 and .copy_pointer.advance == true and .steps == 200 and .lr_q8_init == 1024
       and ([.snapshots[].step] == [25, 50, 100, 150]) and (.curve | length > 0 and all(.lr_q8 == 256))' kv-ptr-adv-train.json > /dev/null \
  || { echo "kv-ptr-adv trained without the resume parity, the route, the advancing copy, 200 steps, the flat rate 256 or all four snapshots" >&2; exit 4; }
for s in $SNAPS; do
  cp "$(printf 'kv-ptr-adv.uorbfy04.step-%06d' $s)" "kv-ptr-adv-s$s.uorbfy04"
  [[ "$(sha256sum "kv-ptr-adv-s$s.uorbfy04" | cut -c1-64)" == "$(jq -r --argjson s $s '.snapshots[] | select(.step == $s) | .checkpoint_sha256' kv-ptr-adv-train.json)" ]] \
    || { echo "SNAPSHOT $s IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
done
mv kv-ptr-adv.uorbfy04 kv-ptr-adv-s200.uorbfy04
[[ "$(sha256sum kv-ptr-adv-s200.uorbfy04 | cut -c1-64)" == "$(jq -r .checkpoint_sha256 kv-ptr-adv-train.json)" ]] \
  || { echo "THE FINAL FILE IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
cp "$R466/nokv.uorbfy04" .
for s in $SNAMES; do
  "$B" gate0b-ablate --target copy --ckpt "kv-ptr-adv-$s.uorbfy04" --out "kv-ptr-adv-$s-ablated.uorbfy04"
done
sha256sum ./*.uorbfy04 > artifacts.sha256

ARMS=""; for s in $SNAMES; do ARMS="$ARMS kv-ptr-adv-$s kv-ptr-adv-$s-ablated"; done; ARMS="${ARMS# } nokv"
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for A in $ARMS; do
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-483 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and (.gpu.gates_checked == true or $nogate)' --argjson nogate "$([[ $A == nokv ]] && echo true || echo false)" "$R" > /dev/null \
      || { echo "[$A $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
    bash "$SCORE" "$A" "$A.uorbfy04" "$A-$S-client" "${DATA[$S]}" "$S"
    jq -c ".replies | $quad" "$A-$S-client/score.json" > "$A-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$A-$S-replay-replies.json"
    cmp -s "$A-$S-client-replies.json" "$A-$S-replay-replies.json" || { echo "[$A $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$A-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$A $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $A == *-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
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
# SHEET.md section 4: the dev curve against claude-468's s5000 (P 6, Q 5, 105 pairs, 233 complete,
# role_swapped 22, 0 acknowledgements, ablated imperative acks 64/84). No panel is drawn whatever the result.
jq --slurpfile w wording.json --arg names "$SNAMES" '
  ($names | split(" ")) as $N |
  def ack(a): ($w[0] | map(select(.arm == a))[0].by_form | map(.ack) | add);
  def imp(a): ($w[0] | map(select(.arm == a))[0].by_form | map(select(.form == "imperative"))[0].ack);
  . as $sum |
  def v(a; s; f): ($sum | map(select(.arm == a and .set == s))[0])[f];
  def snaps(s; f): (reduce $N[] as $n ({}; . + {($n): v("kv-ptr-adv-" + $n; s; f)}));
  def abl(s; f): (reduce $N[] as $n ({}; . + {($n): v("kv-ptr-adv-" + $n + "-ablated"; s; f)})) + {nokv: v("nokv"; s; f)};
  snaps("P"; "fact_hits") as $p | snaps("Q"; "fact_hits") as $q | snaps("m2-fresh256"; "complete") as $m |
  snaps("m2-fresh256"; "pairs") as $mp | snaps("m2-fresh256"; "no_memory_complete") as $mn |
  snaps("m2-fresh256"; "role_swapped_complete") as $mr |
  abl("P"; "fact_hits") as $pa | abl("Q"; "fact_hits") as $qa | abl("m2-fresh256"; "complete") as $ma |
  (reduce $N[] as $n ({}; . + {($n): ack("kv-ptr-adv-" + $n)})) as $ak |
  (reduce $N[] as $n ({}; . + {($n): imp("kv-ptr-adv-" + $n + "-ablated")})) as $ab |
  if ([$p, $q, $m, $mp, $mn, $mr, $pa, $qa, $ma, $ak, $ab] | map(.[]) | all(type == "number"))
     and ([$p, $q, $m, $mp, $mn, $mr, $ak, $ab] | all(length == ($N | length)))
  then . else error("a verdict input is missing or not a number") end |
  ([$pa, $qa, $ma] | map(.[]) | all(. == 0)) as $ctl |
  {P_exact: $p, Q_exact: $q, m2_complete: $m, m2_pairs: $mp, m2_no_memory_complete: $mn, m2_role_swapped_complete: $mr,
   ablated_and_nokv: {P: $pa, Q: $qa, m2_complete: $ma},
   m2_acknowledgements: $ak, m2_imperative_acks_ablated: $ab,
   claude_468_s5000: {P: 6, Q: 5, pairs: 105, complete: 233, role_swapped: 22, no_memory: 0, acknowledgements: 0,
                      imperative_acks_ablated: 64},
   TRUNK_ACK_SHORTCUT_GONE: ($ab | map_values(. <= 5)),
   CONTROLS_ZERO: $ctl,
   P_AND_Q_KEPT: (reduce $N[] as $n ({}; . + {($n): ($p[$n] > 0 and $q[$n] > 0)})),
   best_snapshot: ([$N[] | {s: ., p: $mp[.]}] | max_by(.p)),
   instrument: "the binary replays claude-468 s5000 to claude-468 digests on P, Q and m2-fresh256",
   client_equals_replay: "all scored rows", replay_diffs_wick: 0, m1_digest: "pending (laptop)"}' summary.json > verdict.json
cat verdict.json
jq -c '.[] | {arm, by_form}' wording.json
sha256sum ./*.json > reports.sha256
echo "GATE0S_DEV_DONE $(date -u +%FT%TZ)"
