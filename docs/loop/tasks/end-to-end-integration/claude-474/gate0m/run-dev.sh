#!/usr/bin/env bash
# [claude] claude-474 on Wick (Gate 0m, one arm): kv-ptr-adv with the four-head read (--kv-heads 4),
# trained from fa (claude-448's banded base) for 5,000 steps with --freeze-below 4 and every other
# flag, the seed, the schedule and the v3 file of claude-471, unchanged; snapshots at 2,000 and 3,500;
# the final file ablated (every head's copy gate g = 0); every file scored with claude-466's nokv on
# P, Q and m2-fresh256 through the replay (--gpu, every head compared) and the ordinary client; the
# per-wording table, the "current" and "now" job and home counts and the per-head read weights by
# wording; the frozen slices of every saved file checked against fa byte for byte; the verdict of
# SHEET.md section 4 (the owner's dev bar). No sealed panel is read here.
# Fails closed: another process on the GPU or too little free memory; any input off its pin; a train
# report without the route, the copy pointer with four heads, 5,000 steps, both snapshots or the
# freeze; a frozen slice that moved in any saved file; any GPU token, read or gate diff on any head;
# any client error; any client/replay difference in reply text or stop; an ablated gate that is not 0;
# a set of the wrong size.
# usage: run-dev.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_474_BIN (CUDA build of this
# branch), UOR_474_CHAT (uor-chat built from this branch: the four-head client), UOR_462_TOKENIZER,
# UOR_474_FA (claude-448's fa), UOR_470_DATA (the gate0f-data --mix v3 file), UOR_466_PANEL (the
# folder holding the m2-fresh256 inputs.json and labels.json), UOR_466_RUN (claude-466's run2: its
# nokv file).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_474_BIN:?}; T=${UOR_462_TOKENIZER:?}; FA=${UOR_474_FA:?}; CHAT=${UOR_474_CHAT:?}
DIALOGS=${UOR_470_DATA:?}; PANEL=${UOR_466_PANEL:?}; R466=${UOR_466_RUN:?}
# The two client scripts read the client from UOR_462_CHAT.
export UOR_462_CHAT=$CHAT
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
FA_SHA=c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
# The GPU is shared (L-005): never touch another process; refuse to start beside one.
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 16000 )); then
  echo "THE GPU IS IN USE OR LACKS 16 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B 36996ed4bbc90326dbf2c2b4d17da52fbeb53afb6739dab2efb40a38cf370cc4" \
            "$CHAT bc1eb3f94e3ff1ed9a9dc2637613ac297cd25fc963bfe0c6c91c4e55699a7614" \
            "$FA $FA_SHA" \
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
# The data file is the v3 mix with no acknowledgement turn (the generator refuses otherwise).
jq -e '.unit == "claude-470" and .mix == "v3" and .v3_ack_turns == 0 and (.dialogs_by_kind | has("ack") | not)' "$DIALOGS" > /dev/null \
  || { echo "THE DATA FILE IS NOT THE v3 MIX WITHOUT ACKNOWLEDGEMENTS" >&2; exit 10; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$FA" "$T" "$DIALOGS" "${DATA[P]}" "${DATA[Q]}" "$PANEL/inputs.json" "$PANEL/labels.json" \
  "$HERE/run-dev.sh" "$WORDING" "$FRESH" "$SCORE" "$B" "$CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# m2-fresh256 through the replay (--gpu) and the client; fails closed on any difference.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-474 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.panel == "m2-fresh256" and .arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not m2-fresh256's 256 rows" >&2; exit 7; }
  # wording.jq pairs k with k^1 by array position: the replies must be in k order.
  jq -e '[.arms.active.replies[].k] == [range(256)]' "$R" > /dev/null || { echo "[$L fresh] replies not in k order" >&2; exit 7; }
  if [[ $L == kv4-ablated ]] && ! jq -e '.active_reply_mean_g == 0' "$R" > /dev/null; then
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

echo "=== train kv4 (4 heads) from fa, 5,000 steps, snapshots 2,000 and 3,500 $(date -u +%FT%TZ)"
"$B" gate0b-train --unit claude-474 --base "$FA" --base-sha256 "$FA_SHA" \
  --dialogs "$DIALOGS" --tokenizer "$T" --arm kv-ptr-adv --steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
  --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --kv-trunk-grad --snapshot-at 2000,3500 --freeze-below 4 \
  --kv-heads 4 --out-ckpt kv4.uorbfy04 --out-report kv4-train.json
jq -e '.kv_trunk_grad == true and .copy_pointer.dim > 0 and .copy_pointer.advance == true and .copy_pointer.heads == 4
       and (.copy_pointer.extra_b_q14 | length) == 3 and .steps == 5000
       and ([.snapshots[].step] == [2000, 3500]) and .freeze_below == 4 and .frozen_slices > 0' kv4-train.json > /dev/null \
  || { echo "kv4 trained without the route, the four-head advancing copy, 5,000 steps, both snapshots or the freeze" >&2; exit 4; }
for s in 2000 3500; do
  cp "kv4.uorbfy04.step-00$s" "kv4-s$s.uorbfy04"
  [[ "$(sha256sum "kv4-s$s.uorbfy04" | cut -c1-64)" == "$(jq -r --argjson s $s '.snapshots[] | select(.step == $s) | .checkpoint_sha256' kv4-train.json)" ]] \
    || { echo "SNAPSHOT $s IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
done
# The frozen slices (embeddings, layers 0-3) of every saved file equal fa's byte for byte, the carry
# band and the vocab tables equal fa's, and some other trunk or head slice moved (ORDER).
for A in kv4-s2000 kv4-s3500 kv4; do
  "$B" gate0b-freeze-check --base "$FA" --ckpt "$A.uorbfy04" --freeze-below 4 --out "$A-freeze-check.json" \
    || { echo "[$A] A FROZEN SLICE MOVED, OR NOTHING ELSE DID" >&2; exit 4; }
done
# claude-466's nokv, byte-identical (no read): the no-read floor.
cp "$R466/nokv.uorbfy04" .
"$B" gate0b-ablate --target copy --ckpt kv4.uorbfy04 --out kv4-ablated.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256

ARMS="kv4-s2000 kv4-s3500 kv4 kv4-ablated nokv"
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for A in $ARMS; do
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-474 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and (.gpu.gates_checked == true or $nogate)' --argjson nogate "$([[ $A == nokv ]] && echo true || echo false)" "$R" > /dev/null \
      || { echo "[$A $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
    bash "$SCORE" "$A" "$A.uorbfy04" "$A-$S-client" "${DATA[$S]}" "$S"
    jq -c ".replies | $quad" "$A-$S-client/score.json" > "$A-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$A-$S-replay-replies.json"
    cmp -s "$A-$S-client-replies.json" "$A-$S-replay-replies.json" || { echo "[$A $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$A-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$A $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $A == kv4-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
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
# The per-head read on m2-fresh256, by wording: each head's summed Q15 weight on the asked turn, the
# other fact turn and the rest, and its first-step gate (the owner's "did the heads specialize").
for A in kv4-s2000 kv4-s3500 kv4; do
  jq -c --arg a "$A" '{arm: $a, by_wording: .arms.active.read_heads_by_wording}' "$A-fresh-replay.json"
done | jq -s . > heads.json
jq -e 'length == 3 and all(.[]; (.by_wording | type == "array" and length == 12)
       and all(.by_wording[]; (.heads | length) == 4
         and all(.heads[]; ([.p_asked, .p_other, .p_rest, .g_first_sum] | all(type == "number")))))' heads.json > /dev/null \
  || { echo "THE PER-HEAD TABLE IS MISSING OR NOT 4 HEADS ON 12 WORDINGS" >&2; exit 7; }
# SHEET.md section 4: the owner's dev bar. "current" job = the 84 m2-fresh256 job rows whose question
# holds "current"; "now" job = the 44 job rows whose question holds "now" and not "current"; the same
# two splits of the home rows are reported. PASS is the owner's bar to unlock a new blind read.
jq --slurpfile w wording.json '
  def grp(a; cue; job): [$w[0][] | select(.arm == a) | .by_wording[]
      | select((.q | test("job"; "i")) == job)
      | select(if cue == "current" then (.q | test("current"; "i")) else ((.q | test("\\bnow\\b"; "i")) and ((.q | test("current"; "i")) | not)) end)]
    | {n: (map(.n) | add // 0), asked: (map(.asked) | add // 0), other: (map(.other) | add // 0), ack: (map(.ack) | add // 0), neither: (map(.neither) | add // 0)};
  def allarms(cue; job): {s2000: grp("kv4-s2000"; cue; job), s3500: grp("kv4-s3500"; cue; job), s5000: grp("kv4"; cue; job),
                          ablated: grp("kv4-ablated"; cue; job), nokv: grp("nokv"; cue; job)};
  allarms("current"; true) as $cj | allarms("now"; true) as $nj | allarms("current"; false) as $ch | allarms("now"; false) as $nh |
  if ([$cj[] | .n] | unique) != [84] or ([$nj[] | .n] | unique) != [44]
    then error("the current and now job wordings are not 84 and 44 rows") else . end |
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  def arms(s; f): {s2000: v("kv4-s2000"; s; f), s3500: v("kv4-s3500"; s; f),
                   s5000: v("kv4"; s; f), ablated: v("kv4-ablated"; s; f), nokv: v("nokv"; s; f)};
  arms("P"; "fact_hits") as $p | arms("Q"; "fact_hits") as $q | arms("m2-fresh256"; "complete") as $m |
  arms("m2-fresh256"; "pairs") as $mp | arms("m2-fresh256"; "no_memory_complete") as $mn |
  arms("m2-fresh256"; "role_swapped_complete") as $mr |
  if ([$p, $q, $m, $mp, $mn, $mr] | map(.[]) | all(type == "number")) then . else error("a verdict input is not a number") end |
  {P_exact: $p, Q_exact: $q, m2_complete: $m, m2_pairs: $mp, m2_no_memory_complete: $mn, m2_role_swapped_complete: $mr,
   current_job: $cj, now_job: $nj, current_home: $ch, now_home: $nh,
   CONTROLS_ZERO: ($mn.s5000 == 0 and $p.ablated == 0 and $q.ablated == 0 and $m.ablated == 0
     and $p.nokv == 0 and $q.nokv == 0 and $m.nokv == 0),
   PAIRS_80: ($mp.s5000 >= 80), CURRENT_JOB_60: ($cj.s5000.asked >= 60), NOW_JOB_32: ($nj.s5000.asked >= 32),
   ROLE_SWAPPED_QUARTER: (4 * $mr.s5000 <= $m.s5000),
   PASS: ($mp.s5000 >= 80 and $cj.s5000.asked >= 60 and $nj.s5000.asked >= 32 and 4 * $mr.s5000 <= $m.s5000
     and $mn.s5000 == 0 and $p.ablated == 0 and $q.ablated == 0 and $m.ablated == 0
     and $p.nokv == 0 and $q.nokv == 0 and $m.nokv == 0),
   client_equals_replay: "all scored rows", replay_diffs_wick: 0}' summary.json > verdict.json
cat verdict.json
jq -c '.[] | {arm, by_form}' wording.json
jq -c '{ckpt_sha256, frozen_slices, frozen_slices_moved, unfrozen_trunk_or_head_slices_moved, pass}' kv4*-freeze-check.json
sha256sum ./*.json > reports.sha256
echo "GATE0M_DEV_DONE $(date -u +%FT%TZ)"
