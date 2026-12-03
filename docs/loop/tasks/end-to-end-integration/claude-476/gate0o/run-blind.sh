#!/usr/bin/env bash
# [claude] claude-476 on Wick: the one blind M2 read the owner released on 2026-12-03T00:43:12Z. claude-474's
# frozen s2000 (kv-ptr-adv, four heads, from fa with layers 0-3 frozen, 2,000 steps on the v3 mix; 41fedee0...),
# its ablation (every head's copy gate g = 0, made by controls.sh with claude-474's gate0b-ablate) and
# claude-466's nokv, each scored once on the newly drawn sealed panel through the replay (--gpu, every head
# compared) and the ordinary client (uor-chat); pairs, complete, no_memory, role_swapped, the per-wording table
# and the training-file overlap counts. No training. Copied from claude-473's run-blind.sh; changed: the files,
# the binaries (claude-474's own build), the unit and panel names, and the four-head GPU check.
# Fails closed: the panel or ablated pins unset; another process on the GPU or too little free memory; any
# input off its pin; a replay not read under the panel's own pins; any GPU token, read or gate diff, or a
# replay of s2000 or ablated that did not compare four heads; any client/replay difference; an ablated gate
# that is not 0; a panel that is not 128 pairs of one context and two questions.
# Blind: every jq that reads panel text sends its stderr to panel-jq.err; nothing here prints a literal.
# usage: run-blind.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_476_BIN (claude-474's CUDA
# butterfly-v4, 36996ed4...), UOR_462_CHAT (claude-474's uor-chat, bc1eb3f9...), UOR_462_TOKENIZER,
# UOR_476_CONTROLS (controls.sh's run: s2000, s2000-ablated and nokv), UOR_476_DATA (the v3 training
# file, for the overlap count), UOR_476_PANEL (~/work/claude/c476/draw/sealed).
set -Eeuo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The sealed panel, from the drawer's report. Set in a reviewed commit before the run.
PANEL_INPUTS_SHA=a2d8aa9051706f38c6fb91e77d8e406f33b1b0a9d59796ea631a0b8ad8b2fbb6
PANEL_LABELS_SHA=0c8044b9e529f5adb6ccdc2783d0371df7d1da245221d167b239b9ab4e969528
BIN_SHA=36996ed4bbc90326dbf2c2b4d17da52fbeb53afb6739dab2efb40a38cf370cc4
S2000_SHA=41fedee039c671c713ebb0c7565beb15728d7692d2751c199840a29a724cfa94
ABLATED_SHA=8f0b94a896e0381217cc62b3e8efa0ded3a75392e61161bbef5fa53395773d80
B=${UOR_476_BIN:?}; T=${UOR_462_TOKENIZER:?}; : "${UOR_462_CHAT:?}"
RC=${UOR_476_CONTROLS:?}; DIALOGS=${UOR_476_DATA:?}; PANEL=${UOR_476_PANEL:?}
E="$HERE/../.."
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
if [[ $PANEL_INPUTS_SHA == PENDING_DRAW || $PANEL_LABELS_SHA == PENDING_DRAW ]]; then
  echo "THE PANEL PINS ARE NOT SET; not starting" >&2; exit 11; fi
if [[ $ABLATED_SHA == PENDING_CONTROLS ]]; then echo "THE ABLATED PIN IS NOT SET; not starting" >&2; exit 11; fi
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
# The GPU is shared (L-005): never touch another process; refuse to start beside one.
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 16000 )); then
  echo "THE GPU IS IN USE OR LACKS 16 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B $BIN_SHA" \
            "$UOR_462_CHAT bc1eb3f94e3ff1ed9a9dc2637613ac297cd25fc963bfe0c6c91c4e55699a7614" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 03987e056ce6ef4e905d2fb6c006fcfa9186b56a6ead10f3984427666c9a9561" \
            "$FRESH 4545159df79cb1a7b73f3f45285b4dd763a381246f11d4746384d47914b0388a" \
            "$WORDING b5c90e2c957c57e688fddd0f9c3ef9aae0de8b244d7924f664aaf150147961e4" \
            "$RC/s2000.uorbfy04 $S2000_SHA" \
            "$RC/s2000-ablated.uorbfy04 $ABLATED_SHA" \
            "$RC/nokv.uorbfy04 1ed60d174542fe50b254e1940982e31ac0c3703e4edfe855c332ebab7e47e1c0" \
            "$PANEL/inputs.json $PANEL_INPUTS_SHA" \
            "$PANEL/labels.json $PANEL_LABELS_SHA"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
mkdir -p "$RUN"; cd "$RUN"
# Blindness (FIT should-fix 1): every jq that reads panel text sends its stderr to panel-jq.err, so an
# error message quoting a literal never reaches the terminal; a failure prints only this fixed line.
trap 'echo "FAILED at run-blind.sh line $LINENO; panel-reading errors are in $RUN/panel-jq.err, not printed" >&2' ERR
sha256sum "$T" "$DIALOGS" "$PANEL/inputs.json" "$PANEL/labels.json" "$HERE/run-blind.sh" "$WORDING" "$FRESH" \
  "$B" "$UOR_462_CHAT" "$RC"/s2000.uorbfy04 "$RC"/s2000-ablated.uorbfy04 "$RC"/nokv.uorbfy04 > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# The panel through the replay (--gpu) and the client; claude-468's fresh(), unchanged but for the unit.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-476 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --pin-inputs "$PANEL_INPUTS_SHA" --pin-labels "$PANEL_LABELS_SHA" --panel-name claude-476-sealed \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu > "$L-fresh-replay.log" 2>&1
  jq -e --arg i "$PANEL_INPUTS_SHA" --arg l "$PANEL_LABELS_SHA" \
    '.panel == "claude-476-sealed" and .inputs_sha256 == $i and .labels_sha256 == $l' "$R" > /dev/null \
    || { echo "[$L] THE REPLAY DID NOT READ THE SEALED PANEL UNDER ITS PINS" >&2; exit 7; }
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0
         and ((.gpu.gates_checked == true and .gpu.heads == 4) or $nogate)' --argjson nogate "$([[ $L == nokv ]] && echo true || echo false)" "$R" > /dev/null \
    || { echo "[$L] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.arms.active.rows == 256' "$R" > /dev/null || { echo "[$L] not 256 rows" >&2; exit 7; }
  jq -e '[.arms.active.replies[].k] == [range(256)]' "$R" > /dev/null || { echo "[$L] replies not in k order" >&2; exit 7; }
  if [[ $L == ablated ]] && ! jq -e '.active_reply_mean_g == 0' "$R" > /dev/null; then
    echo "[$L] THE ABLATED GATE IS NOT 0" >&2; exit 8; fi
  jq -cS --slurpfile tk "$T" '($tk[0].model.vocab | to_entries | map({key: (.value|tostring), value: .key}) | from_entries) as $v
    | def dec: map($v[tostring]) | join("") | gsub("Ġ"; " ") | ltrimstr(" ");
    [(.cases // .)[] | [(.segments[] | select(.kind == "Context") | {role: "user", content: (.token_ids | dec)}), {role: "user", content: (.query_ids | dec)}]]' \
    "$PANEL/inputs.json" > "$L-fresh-panel-turns.json" 2>> panel-jq.err
  for k in $(seq 0 255); do jq -c . "$(printf '%s/%03d.json' "$L-fresh-conv" "$k")" 2>> panel-jq.err; done \
    | jq -cSs . > "$L-fresh-exported-turns.json" 2>> panel-jq.err
  cmp -s "$L-fresh-panel-turns.json" "$L-fresh-exported-turns.json" \
    || { echo "[$L] THE EXPORTED CONVERSATIONS ARE NOT THE PANEL'S TURNS" >&2; exit 7; }
  # 128 pairs (FIT should-fix 2): rows 2i and 2i+1 share every told turn and ask different questions.
  jq -e 'length == 256 and ([range(128) as $i | (.[2*$i][:-1] == .[2*$i+1][:-1]) and (.[2*$i][-1] != .[2*$i+1][-1])] | all)' \
    "$L-fresh-exported-turns.json" > /dev/null 2>> panel-jq.err \
    || { echo "[$L] THE PANEL IS NOT 128 PAIRS OF ONE CONTEXT AND TWO QUESTIONS" >&2; exit 7; }
  bash "$FRESH" "$C" "$L-fresh-conv" "$L-fresh-client" > "$L-fresh-client.log" 2>&1
  jq -c '[.[] | [.k, .reply, .stop]]' "$L-fresh-client/replies.json" > "$L-fresh-client-replies.json" 2>> panel-jq.err
  jq -c '[.arms.active.replies[] | [.k, .reply, .stop]]' "$R" > "$L-fresh-replay-replies.json" 2>> panel-jq.err
  cmp -s "$L-fresh-client-replies.json" "$L-fresh-replay-replies.json" \
    || { echo "[$L] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
  jq -s -f "$WORDING" "$R" "$L-fresh-exported-turns.json" > "$L-fresh-wording.json" 2>> panel-jq.err
  echo "[$L] client == replay on 256/256 (text and stop); gpu diffs 0"
}

cp "$RC/s2000.uorbfy04" s2000.uorbfy04
cp "$RC/s2000-ablated.uorbfy04" ablated.uorbfy04
cp "$RC/nokv.uorbfy04" nokv.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256
ARMS="s2000 ablated nokv"
for A in $ARMS; do echo "=== score $A $(date -u +%FT%TZ)"; fresh "$A" "$A.uorbfy04"; done
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv

# Overlap with the training file, counts only (no literal printed): panel turns (told facts and
# questions) whose exact text occurs anywhere in the v3 dialogs file.
jq -r '.[][] | .content' s2000-fresh-exported-turns.json 2>> panel-jq.err | sort -u > panel-turn-texts.txt
n_turns=$(wc -l < panel-turn-texts.txt); n_hit=0
intrain() { local rc=0; grep -qF -- "$1" "$DIALOGS" || rc=$?; (( rc < 2 )) || { echo "OVERLAP GREP FAILED" >&2; exit 12; }; return $rc; }
while IFS= read -r line; do if intrain "$line"; then n_hit=$((n_hit + 1)); fi; done < panel-turn-texts.txt
q_texts=$(jq -r '.[] | .[-1].content' s2000-fresh-exported-turns.json 2>> panel-jq.err | sort -u)
n_q=$(printf '%s\n' "$q_texts" | wc -l); n_qhit=0
while IFS= read -r line; do if intrain "$line"; then n_qhit=$((n_qhit + 1)); fi; done <<< "$q_texts"
jq -n --argjson t "$n_turns" --argjson th "$n_hit" --argjson q "$n_q" --argjson qh "$n_qhit" \
  '{distinct_turns: $t, turns_in_training_file: $th, distinct_questions: $q, questions_in_training_file: $qh}' > overlap.json
rm panel-turn-texts.txt

for A in $ARMS; do
  jq -c --arg a "$A" '{arm: $a, complete: .arms.active.complete, pairs: .arms.active.pairs_both_complete_distinct,
    eos: .arms.active.eos, value_in_reply: .arms.active.value_in_reply,
    no_memory_complete: .arms.no_memory.complete, role_swapped_complete: .arms.role_swapped.complete,
    decode_tok_per_s_x1000, digest: .replay_digest}' "$A-fresh-replay.json"
done | jq -s . > summary.json
for A in $ARMS; do
  jq -c --arg a "$A" '{arm: $a, by_form: (group_by(.form) | map({form: .[0].form, n: (map(.n) | add),
    asked: (map(.asked) | add), other: (map(.other) | add), ack: (map(.ack) | add), neither: (map(.neither) | add)})),
    by_wording: .}' "$A-fresh-wording.json"
done | jq -s . > wording.json
# SHEET.md section 4.
jq --slurpfile ov overlap.json '
  def v(a; f): (map(select(.arm == a))[0])[f];
  {pairs: v("s2000"; "pairs"), complete: v("s2000"; "complete"),
   role_swapped_complete: v("s2000"; "role_swapped_complete"), no_memory_complete: v("s2000"; "no_memory_complete"),
   ablated_pairs: v("ablated"; "pairs"), ablated_complete: v("ablated"; "complete"),
   nokv_pairs: v("nokv"; "pairs"), nokv_complete: v("nokv"; "complete")} as $x
  | if ($x | map(type == "number") | all) then . else error("a verdict input is not a number") end
  | $x + {
   instrument_complete: false,
   M2_PASS_before_M1_check: ($x.pairs >= 52 and $x.role_swapped_complete <= ($x.complete / 4) and $x.ablated_pairs == 0 and $x.ablated_complete == 0 and $x.nokv_pairs == 0 and $x.nokv_complete == 0 and $x.no_memory_complete == 0),
   pairs_at_52_but_controls_high: ($x.pairs >= 52 and ($x.role_swapped_complete > ($x.complete / 4) or $x.ablated_pairs > 0 or $x.ablated_complete > 0 or $x.nokv_pairs > 0 or $x.nokv_complete > 0 or $x.no_memory_complete > 0)),
   overlap: $ov[0], client_equals_replay: "all scored rows", replay_diffs_wick: 0, m1_digest: "pending"}' summary.json > verdict.json
cat verdict.json
sha256sum ./*.json > reports.sha256
echo "GATE0O_BLIND_DONE $(date -u +%FT%TZ)"
