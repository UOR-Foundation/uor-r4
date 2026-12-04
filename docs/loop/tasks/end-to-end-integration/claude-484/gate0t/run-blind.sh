#!/usr/bin/env bash
# [claude] claude-484 on Wick: the one blind M2 read the owner released on 2026-12-04T08:53:31Z. claude-483's
# s100 (kv-ptr-adv, one read head, claude-468 s5000 resumed with --resume-kv and trained 100 steps on the
# v2-noack mix at a flat rate of 256; f2f33002...), its ablation (copy gate g = 0, made by claude-483's run with
# gate0b-ablate --target copy; f74192ed...) and claude-466's nokv, each scored once on the newly drawn sealed
# panel through the replay (--gpu) and the ordinary client (uor-chat); pairs, complete, no_memory,
# role_swapped, the per-wording table and the training-file overlap counts. No training. Copied from
# claude-478's run-blind.sh; changed: the files, the unit and panel names, the kit-identity digest and counts
# (claude-483's s100 on m2-fresh256), and the overlap count over the v2, v2-noack and v4 training files.
# Fails closed: the panel pins unset; another process on the GPU or too little free memory; any input off its
# pin; the kit not giving claude-483's m2-fresh256 digest for s100; a replay not read under the panel's own
# pins; any GPU token, read or gate diff, or a gated replay that did not check gates; any client/replay
# difference; an ablated gate that is not 0; a panel that is not 128 pairs of one context and two questions.
# Blind: every jq that reads panel text sends its stderr to panel-jq.err; nothing here prints a literal.
# usage: run-blind.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_484_BIN (claude-469's CUDA
# butterfly-v4, 3b9f59a3...), UOR_462_CHAT (claude-468's uor-chat, 21323895...), UOR_462_TOKENIZER,
# UOR_483_RUN (claude-483's run1: kv-ptr-adv-s100.uorbfy04, kv-ptr-adv-s100-ablated.uorbfy04, nokv.uorbfy04),
# UOR_477_DATA, UOR_468_V2 and UOR_481_DATA (the v2-noack, v2 and v4 training files, for the overlap count),
# UOR_466_PANEL (the m2-fresh256 folder, for the kit-identity check), UOR_484_PANEL (~/work/claude/c484/draw/sealed).
set -Eeuo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The sealed panel, from the drawer's report. Set in a reviewed commit before the run.
PANEL_INPUTS_SHA=8314f26b49478aebc575923748f2f6f83fe01fd61589e97f4fbcfaceeeb8cb30
PANEL_LABELS_SHA=57d9d5311b47fe25a6cf829ac0819e5e6658a3f14cb43174338330cb2c951345
BIN_SHA=3b9f59a33fd39c4cb10040b0c84ad4e0777af9385be3663f53147c29ed03ba2b
S100_SHA=f2f33002d300b75b7216b9adb5634c05ff05f5e1d1b5a0875f144d827ec98811
ABLATED_SHA=f74192ed0d1ab742e0b29704ec50412d6c7957be482de6f940ef682bdafda5b5
DEV_DIGEST=8f280bc43667f9c16fccaff6a4f8b94dde41157aa7277873eab906f62089bfd2
B=${UOR_484_BIN:?}; T=${UOR_462_TOKENIZER:?}; : "${UOR_462_CHAT:?}"
RC=${UOR_483_RUN:?}; DIALOGS=${UOR_477_DATA:?}; V2=${UOR_468_V2:?}; V4=${UOR_481_DATA:?}; PANEL=${UOR_484_PANEL:?}; DEV=${UOR_466_PANEL:?}
E="$HERE/../.."
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
if [[ $PANEL_INPUTS_SHA == PENDING_DRAW || $PANEL_LABELS_SHA == PENDING_DRAW ]]; then
  echo "THE PANEL PINS ARE NOT SET; not starting" >&2; exit 11; fi
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
# The GPU is shared (L-005): never touch another process; refuse to start beside one.
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 16000 )); then
  echo "THE GPU IS IN USE OR LACKS 16 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B $BIN_SHA" \
            "$UOR_462_CHAT 213238951bd5bb5618c59254e4c1ca91f0c35d00a330cde5d3b64c59b99d30c5" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 0a3fdf87c1e7af60a63f6bbcc09073727e40926945da8e0a31aa97459ebe65fe" \
            "$V2 d438b71c3e64c62cb5bbf563601d256539096e0c50bef40288f72ba17243d9fd" \
            "$V4 0be42882ffd93a45f5d85cc05bf8aeac9584ea166958a6ee5e708c063751ba72" \
            "$FRESH 4545159df79cb1a7b73f3f45285b4dd763a381246f11d4746384d47914b0388a" \
            "$WORDING b5c90e2c957c57e688fddd0f9c3ef9aae0de8b244d7924f664aaf150147961e4" \
            "$RC/kv-ptr-adv-s100.uorbfy04 $S100_SHA" \
            "$RC/kv-ptr-adv-s100-ablated.uorbfy04 $ABLATED_SHA" \
            "$DEV/inputs.json 1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a" \
            "$DEV/labels.json 3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be" \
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
sha256sum "$T" "$DIALOGS" "$V2" "$V4" "$PANEL/inputs.json" "$PANEL/labels.json" "$HERE/run-blind.sh" "$WORDING" "$FRESH" \
  "$B" "$UOR_462_CHAT" "$RC"/kv-ptr-adv-s100.uorbfy04 "$RC"/kv-ptr-adv-s100-ablated.uorbfy04 "$RC"/nokv.uorbfy04 "$DEV/inputs.json" "$DEV/labels.json" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

# Kit identity (before any sealed row is read): this kit, on m2-fresh256 with no panel flags, must give
# claude-483's own digest and counts for s100 (claude-483 scored it with claude-482's build, 56575a69...;
# recorded in claude-483/evidence/run1/verdict.json and evidence/m1-laptop/m1.json). This kit writes no
# head count (one read head), so gates_checked and positions > 0 stand in for claude-476's heads == 4.
"$B" fresh256-replay --unit claude-484 --ckpt "$RC/kv-ptr-adv-s100.uorbfy04" --inputs "$DEV/inputs.json" \
  --labels "$DEV/labels.json" --tokenizer "$T" --out kit-dev-replay.json --conv-dir kit-dev-conv --gpu > kit-dev-replay.log 2>&1
jq -e --arg d "$DEV_DIGEST" '.panel == "m2-fresh256" and .replay_digest == $d and .gpu.positions > 0 and .gpu.gates_checked == true and .gpu.token_diffs == 0
       and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and .arms.active.pairs_both_complete_distinct == 106
       and .arms.active.complete == 234' kit-dev-replay.json > /dev/null \
  || { echo "THE KIT DOES NOT REPRODUCE claude-483's m2-fresh256 s100: $(jq -c '{replay_digest, gpu}' kit-dev-replay.json)" >&2; exit 13; }
echo "[kit] m2-fresh256 s100: digest $DEV_DIGEST, 106 pairs, 234 complete, gpu diffs 0 (claude-483's)"

# The panel through the replay (--gpu) and the client; claude-468's fresh(), unchanged but for the unit.
fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-484 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --pin-inputs "$PANEL_INPUTS_SHA" --pin-labels "$PANEL_LABELS_SHA" --panel-name claude-484-sealed \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu > "$L-fresh-replay.log" 2>&1
  jq -e --arg i "$PANEL_INPUTS_SHA" --arg l "$PANEL_LABELS_SHA" \
    '.panel == "claude-484-sealed" and .inputs_sha256 == $i and .labels_sha256 == $l' "$R" > /dev/null \
    || { echo "[$L] THE REPLAY DID NOT READ THE SEALED PANEL UNDER ITS PINS" >&2; exit 7; }
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0
         and (.gpu.gates_checked == true or $nogate)' --argjson nogate "$([[ $L == nokv ]] && echo true || echo false)" "$R" > /dev/null \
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

cp "$RC/kv-ptr-adv-s100.uorbfy04" s100.uorbfy04
cp "$RC/kv-ptr-adv-s100-ablated.uorbfy04" ablated.uorbfy04
cp "$RC/nokv.uorbfy04" nokv.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256
ARMS="s100 ablated nokv"
for A in $ARMS; do echo "=== score $A $(date -u +%FT%TZ)"; fresh "$A" "$A.uorbfy04"; done
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv

# Overlap with the training file, counts only (no literal printed): panel turns (told facts and
# questions) whose exact text occurs anywhere in the v2, v2-noack or v4 dialogs file.
jq -r '.[][] | .content' s100-fresh-exported-turns.json 2>> panel-jq.err | sort -u > panel-turn-texts.txt
n_turns=$(wc -l < panel-turn-texts.txt); n_hit=0
intrain() { local rc=0; grep -qF -- "$1" "$DIALOGS" "$V2" "$V4" || rc=$?; (( rc < 2 )) || { echo "OVERLAP GREP FAILED" >&2; exit 12; }; return $rc; }
while IFS= read -r line; do if intrain "$line"; then n_hit=$((n_hit + 1)); fi; done < panel-turn-texts.txt
q_texts=$(jq -r '.[] | .[-1].content' s100-fresh-exported-turns.json 2>> panel-jq.err | sort -u)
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
  {pairs: v("s100"; "pairs"), complete: v("s100"; "complete"),
   role_swapped_complete: v("s100"; "role_swapped_complete"), no_memory_complete: v("s100"; "no_memory_complete"),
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
echo "GATE0T_BLIND_DONE $(date -u +%FT%TZ)"
