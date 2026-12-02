#!/usr/bin/env bash
# [claude] claude-475 on Wick (Gate 0n, one arm): claude-474's arm (kv-ptr-adv, four heads, from fa,
# --freeze-below 4, --kv-trunk-grad, seed and flags unchanged) with every batch of 64 holding 32 v3
# dialogs and 32 whole D87 TRAIN dialogues (--replay-corpus), for 2,500 steps with snapshots at 500,
# 1,000, 1,500 and 2,000. Every snapshot and the final file are scored on P, Q and m2-fresh256 through
# the replay (--gpu, every head compared) and the ordinary client; the best dev snapshot (most
# m2-fresh256 pairs, then most complete, then the earliest) is ablated and scored with claude-466's
# nokv. Verdict per SHEET.md section 4. No sealed panel is read here.
# Fails closed: another process on the GPU or too little free memory; any input off its pin; a train
# report without the route, four heads, the replay, 2,500 steps, the four snapshots or the freeze; a
# frozen slice that moved in any saved file; any GPU token, read or gate diff on any head; any client
# error; any client/replay difference in reply text or stop; an ablated gate that is not 0; a set of
# the wrong size.
# usage: run-dev.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_475_BIN (CUDA build of this
# branch), UOR_475_CHAT (uor-chat built from this branch), UOR_462_TOKENIZER, UOR_474_FA (claude-448's
# fa), UOR_470_DATA (the v3 file), UOR_475_D87 (D87 TRAIN train.tokens.u16), UOR_466_PANEL (the
# m2-fresh256 inputs.json and labels.json) and UOR_466_RUN (claude-466's run2: its nokv file).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_475_BIN:?}; T=${UOR_462_TOKENIZER:?}; FA=${UOR_474_FA:?}; CHAT=${UOR_475_CHAT:?}
DIALOGS=${UOR_470_DATA:?}; D87=${UOR_475_D87:?}; PANEL=${UOR_466_PANEL:?}; R466=${UOR_466_RUN:?}
# The two binaries' pins are the SHEET's (Wick build of this branch), not taken from the environment.
B_SHA=a1229d4787223dd49bc111ea0adab31eb67d3d69a471f61aa0687cea8a0e470c
CHAT_SHA=a19858fefba422b1d9dac5742e58bf035f95a8b4ab92de4d260844e85e924f0b
export UOR_462_CHAT=$CHAT
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
FA_SHA=c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae
D87_SHA=ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
# The GPU is shared (L-005): never touch another process; refuse to start beside one.
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 20000 )); then
  echo "THE GPU IS IN USE OR LACKS 20 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B $B_SHA" "$CHAT $CHAT_SHA" "$FA $FA_SHA" "$D87 $D87_SHA" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 03987e056ce6ef4e905d2fb6c006fcfa9186b56a6ead10f3984427666c9a9561" \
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
jq -e '.unit == "claude-470" and .mix == "v3" and .v3_ack_turns == 0 and (.dialogs_by_kind | has("ack") | not)' "$DIALOGS" > /dev/null \
  || { echo "THE DATA FILE IS NOT THE v3 MIX WITHOUT ACKNOWLEDGEMENTS" >&2; exit 10; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$FA" "$T" "$DIALOGS" "${DATA[P]}" "${DATA[Q]}" "$PANEL/inputs.json" "$PANEL/labels.json" \
  "$HERE/run-dev.sh" "$WORDING" "$FRESH" "$SCORE" "$B" "$CHAT" > inputs.sha256
echo "$D87_SHA  $D87" >> inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# m2-fresh256 through the replay (--gpu) and the client; fails closed on any difference.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-475 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0
         and ((.gpu.gates_checked == true and .gpu.heads == 4) or $nogate)' \
     --argjson nogate "$([[ $L == nokv ]] && echo true || echo false)" "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS OR DID NOT COMPARE FOUR HEADS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.panel == "m2-fresh256" and .arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not m2-fresh256's 256 rows" >&2; exit 7; }
  jq -e '[.arms.active.replies[].k] == [range(256)]' "$R" > /dev/null || { echo "[$L fresh] replies not in k order" >&2; exit 7; }
  if [[ $L == best-ablated ]] && ! jq -e '.active_reply_mean_g == 0' "$R" > /dev/null; then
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
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
score() { # arm
  local A=$1 S R
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-475 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and ((.gpu.gates_checked == true and .gpu.heads == 4) or $nogate)' --argjson nogate "$([[ $A == nokv ]] && echo true || echo false)" "$R" > /dev/null \
      || { echo "[$A $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
    bash "$SCORE" "$A" "$A.uorbfy04" "$A-$S-client" "${DATA[$S]}" "$S"
    jq -c ".replies | $quad" "$A-$S-client/score.json" > "$A-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$A-$S-replay-replies.json"
    cmp -s "$A-$S-client-replies.json" "$A-$S-replay-replies.json" || { echo "[$A $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$A-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$A $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $A == best-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
      echo "[$A $S] THE ABLATED GATE IS NOT 0: $(jq -c .copy_gate "$R")" >&2; exit 8; fi
  done
  fresh "$A" "$A.uorbfy04"
}

echo "=== train kv4r: 4 heads from fa, 2,500 steps, 32 v3 + 32 D87 rows per step $(date -u +%FT%TZ)"
"$B" gate0b-train --unit claude-475 --base "$FA" --base-sha256 "$FA_SHA" \
  --dialogs "$DIALOGS" --tokenizer "$T" --arm kv-ptr-adv --steps 2500 --batch 64 --lr-q8 8192 --sft-eos-shift 2 \
  --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --kv-trunk-grad --snapshot-at 500,1000,1500,2000 \
  --freeze-below 4 --kv-heads 4 --replay-corpus "$D87" --replay-sha256 "$D87_SHA" --replay-rows 32 \
  --out-ckpt kv4r.uorbfy04 --out-report kv4r-train.json
jq -e '.kv_trunk_grad == true and .copy_pointer.dim > 0 and .copy_pointer.advance == true and .copy_pointer.heads == 4
       and (.copy_pointer.extra_b_q14 | length) == 3 and .steps == 2500 and .batch == 64
       and ([.snapshots[].step] == [500, 1000, 1500, 2000]) and .freeze_below == 4 and .frozen_slices > 0
       and .replay.rows_per_step == 32 and .replay.dialog_rows_per_step == 32 and .replay.dialogues_used == 80000
       and .replay.corpus_sha256 == $d87' --arg d87 "$D87_SHA" kv4r-train.json > /dev/null \
  || { echo "kv4r trained without the route, four heads, the replay, 2,500 steps, the snapshots or the freeze" >&2; exit 4; }
for s in 500 1000 1500 2000; do
  cp "$(printf 'kv4r.uorbfy04.step-%06d' $s)" "kv4r-s$s.uorbfy04"
  [[ "$(sha256sum "kv4r-s$s.uorbfy04" | cut -c1-64)" == "$(jq -r --argjson s $s '.snapshots[] | select(.step == $s) | .checkpoint_sha256' kv4r-train.json)" ]] \
    || { echo "SNAPSHOT $s IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
done
cp kv4r.uorbfy04 kv4r-s2500.uorbfy04
SNAPS="kv4r-s500 kv4r-s1000 kv4r-s1500 kv4r-s2000 kv4r-s2500"
for A in $SNAPS; do
  "$B" gate0b-freeze-check --base "$FA" --ckpt "$A.uorbfy04" --freeze-below 4 --out "$A-freeze-check.json" \
    || { echo "[$A] A FROZEN SLICE MOVED, OR NOTHING ELSE DID" >&2; exit 4; }
  jq -e '.pass == true' "$A-freeze-check.json" > /dev/null || { echo "[$A] THE FREEZE CHECK DOES NOT SAY PASS" >&2; exit 4; }
done
for A in $SNAPS; do score "$A"; done

# The best dev snapshot: most m2-fresh256 pairs, then most complete, then the earliest step.
BEST=$(for A in $SNAPS; do
  jq -r --arg a "$A" '[.arms.active.pairs_both_complete_distinct, .arms.active.complete, $a] | @tsv' "$A-fresh-replay.json"
done | awk -F'\t' '{split($3, p, "-s"); print $1 "\t" $2 "\t" p[2] "\t" $3}' | sort -t$'\t' -k1,1nr -k2,2nr -k3,3n | head -1 | cut -f4)
echo "$BEST" > best.txt
echo "=== best dev snapshot: $BEST $(date -u +%FT%TZ)"
cp "$BEST.uorbfy04" best.uorbfy04
"$B" gate0b-ablate --target copy --ckpt best.uorbfy04 --out best-ablated.uorbfy04
cp "$R466/nokv.uorbfy04" .
sha256sum ./*.uorbfy04 > artifacts.sha256
score best-ablated
score nokv
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv

ARMS="$SNAPS best-ablated nokv"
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
for A in $SNAPS; do
  jq -c --arg a "$A" '{arm: $a, by_wording: .arms.active.read_heads_by_wording}' "$A-fresh-replay.json"
done | jq -s . > heads.json
jq -e 'length == 5 and all(.[]; (.by_wording | type == "array" and length == 12)
       and all(.by_wording[]; (.heads | length) == 4
         and all(.heads[]; ([.p_asked, .p_other, .p_rest, .g_first_sum] | all(type == "number")))))' heads.json > /dev/null \
  || { echo "THE PER-HEAD TABLE IS MISSING OR NOT 4 HEADS ON 12 WORDINGS" >&2; exit 7; }
# SHEET.md section 4. The owner's bar is read on the best dev snapshot; the curve is every snapshot.
jq --slurpfile w wording.json --arg best "$BEST" '
  def grp(a; cue; job): [$w[0][] | select(.arm == a) | .by_wording[]
      | select((.q | test("job"; "i")) == job)
      | select(if cue == "current" then (.q | test("current"; "i")) else ((.q | test("\\bnow\\b"; "i")) and ((.q | test("current"; "i")) | not)) end)]
    | {n: (map(.n) | add // 0), asked: (map(.asked) | add // 0), other: (map(.other) | add // 0), ack: (map(.ack) | add // 0), neither: (map(.neither) | add // 0)};
  def names: ["kv4r-s500", "kv4r-s1000", "kv4r-s1500", "kv4r-s2000", "kv4r-s2500", "best-ablated", "nokv"];
  def allarms(cue; job): [names[] as $a | {key: $a, value: grp($a; cue; job)}] | from_entries;
  allarms("current"; true) as $cj | allarms("now"; true) as $nj | allarms("current"; false) as $ch | allarms("now"; false) as $nh |
  if ([$cj[] | .n] | unique) != [84] or ([$nj[] | .n] | unique) != [44]
    then error("the current and now job wordings are not 84 and 44 rows") else . end |
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  def arms(s; f): [names[] as $a | {key: $a, value: v($a; s; f)}] | from_entries;
  arms("P"; "fact_hits") as $p | arms("Q"; "fact_hits") as $q | arms("m2-fresh256"; "complete") as $m |
  arms("m2-fresh256"; "pairs") as $mp | arms("m2-fresh256"; "no_memory_complete") as $mn |
  arms("m2-fresh256"; "role_swapped_complete") as $mr |
  if ([$p, $q, $m, $mp, $mn, $mr] | map(.[]) | all(type == "number")) then . else error("a verdict input is not a number") end |
  ([$mp["kv4r-s500"], $mp["kv4r-s1000"], $mp["kv4r-s1500"], $mp["kv4r-s2000"], $mp["kv4r-s2500"]]) as $curve |
  {best: $best, pairs_curve: $curve,
   P_exact: $p, Q_exact: $q, m2_complete: $m, m2_pairs: $mp, m2_no_memory_complete: $mn, m2_role_swapped_complete: $mr,
   current_job: $cj, now_job: $nj, current_home: $ch, now_home: $nh,
   CONTROLS_ZERO: ($mn[$best] == 0 and $p["best-ablated"] == 0 and $q["best-ablated"] == 0 and $m["best-ablated"] == 0
     and $p.nokv == 0 and $q.nokv == 0 and $m.nokv == 0),
   PAIRS_80: ($mp[$best] >= 80), CURRENT_JOB_60: ($cj[$best].asked >= 60), NOW_JOB_32: ($nj[$best].asked >= 32),
   ROLE_SWAPPED_QUARTER: (4 * $mr[$best] <= $m[$best]),
   PASS: ($mp[$best] >= 80 and $cj[$best].asked >= 60 and $nj[$best].asked >= 32 and 4 * $mr[$best] <= $m[$best]
     and $mn[$best] == 0 and $p["best-ablated"] == 0 and $q["best-ablated"] == 0 and $m["best-ablated"] == 0
     and $p.nokv == 0 and $q.nokv == 0 and $m.nokv == 0),
   PEAK_ABOVE_474_S2000: ($mp[$best] > 75), PEAK_STEP: ($best | ltrimstr("kv4r-s") | tonumber),
   HOLDS_AFTER_PEAK: (if $best == "kv4r-s2500" then null else ($curve[4] >= ($curve | max) - 5) end),
   M1: "pending: PASS stands only once the laptop client equals Wick on m2-fresh256 (REPORT)",
   client_equals_replay: "all scored rows", replay_diffs_wick: 0}' summary.json > verdict.json
cat verdict.json
jq -c '.[] | {arm, by_form}' wording.json
jq -c '{ckpt_sha256, frozen_slices, frozen_slices_moved, unfrozen_trunk_or_head_slices_moved, pass}' kv4r*-freeze-check.json
sha256sum ./*.json > reports.sha256
echo "GATE0N_DEV_DONE $(date -u +%FT%TZ)"
