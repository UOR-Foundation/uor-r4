#!/usr/bin/env bash
# [claude] claude-476 step 1 on Wick (no training): the controls on claude-474's frozen s2000
# (41fedee0...fa94). Makes s2000-ablated with claude-474's own gate0b-ablate --target copy, then scores
# s2000, s2000-ablated and claude-466's nokv on P, Q and m2-fresh256 through the replay (--gpu, every head
# compared) and the ordinary client, with claude-474's own binaries (the build that wrote s2000).
# s2000's three replay digests must equal the ones claude-474 recorded, so this is a re-read, not a new
# measurement. The stop rule (ORDER step 3) is CONTROLS_ZERO: s2000-ablated and nokv give 0 P and Q fact
# hits, 0 m2-fresh256 complete and 0 pairs.
# Fails closed: another process on the GPU or too little free memory; any input off its pin; s2000's digests
# not claude-474's; any GPU token, read or gate diff; any client/replay difference in reply text or stop;
# an ablated gate that is not 0; a set of the wrong size.
# usage: controls.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_474_RUN (claude-474's run1),
# UOR_474_BUILD (~/work/claude/c474), UOR_462_TOKENIZER, UOR_466_PANEL (m2-fresh256) and UOR_466_RUN
# (claude-466's run2: its nokv file).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
R474=${UOR_474_RUN:?}; C474=${UOR_474_BUILD:?}; T=${UOR_462_TOKENIZER:?}; PANEL=${UOR_466_PANEL:?}; R466=${UOR_466_RUN:?}
B=$C474/target-cuda/release/butterfly-v4
export UOR_462_CHAT=$C474/target-chat/release/uor-chat
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$E/claude-466/gate0f/fresh-client.sh"
WORDING="$E/claude-468/gate0h/wording.jq"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
S2000_SHA=41fedee039c671c713ebb0c7565beb15728d7692d2751c199840a29a724cfa94
# claude-474's recorded s2000 digests (claude-474 evidence/run1/summary.json).
declare -A WANT=([P]=5f492f44f2221245b6a8c5ae69621fd8a5d57ad9db2646369fb92cdc116b2452
                 [Q]=a8d9e768061080c79a9db5655cfec70b338fdd4a934b467aaf0f8d64d6003d33
                 [fresh]=5e151019a2adb19215fc303464933cf4913d6ce72062299e442ea0f5b9b49279)
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]] \
   || (( $(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1) < 16000 )); then
  echo "THE GPU IS IN USE OR LACKS 16 GB FREE; not starting:" >&2
  nvidia-smi --query-compute-apps=pid,used_memory --format=csv >&2; exit 9
fi
for pair in "$B 36996ed4bbc90326dbf2c2b4d17da52fbeb53afb6739dab2efb40a38cf370cc4" \
            "$UOR_462_CHAT bc1eb3f94e3ff1ed9a9dc2637613ac297cd25fc963bfe0c6c91c4e55699a7614" \
            "$R474/kv4-s2000.uorbfy04 $S2000_SHA" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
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
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$T" "${DATA[P]}" "${DATA[Q]}" "$PANEL/inputs.json" "$PANEL/labels.json" "$HERE/controls.sh" \
  "$WORDING" "$FRESH" "$SCORE" "$B" "$UOR_462_CHAT" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

fresh() { # label checkpoint
  local L=$1 C=$2 R="$1-fresh-replay.json"
  "$B" fresh256-replay --unit claude-476 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0
         and ((.gpu.gates_checked == true and .gpu.heads == 4) or $nogate)' \
     --argjson nogate "$([[ $L == nokv ]] && echo true || echo false)" "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS OR DID NOT COMPARE FOUR HEADS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.panel == "m2-fresh256" and .arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not m2-fresh256's 256 rows" >&2; exit 7; }
  jq -e '[.arms.active.replies[].k] == [range(256)]' "$R" > /dev/null || { echo "[$L fresh] replies not in k order" >&2; exit 7; }
  if [[ $L == s2000-ablated ]] && ! jq -e '.active_reply_mean_g == 0' "$R" > /dev/null; then
    echo "[$L fresh] THE ABLATED GATE IS NOT 0" >&2; exit 8; fi
  if [[ $L == s2000 && "$(jq -r .replay_digest "$R")" != "${WANT[fresh]}" ]]; then
    echo "[$L fresh] THE DIGEST IS NOT claude-474's" >&2; exit 11; fi
  for k in $(seq 0 255); do jq -c . "$(printf '%s/%03d.json' "$L-fresh-conv" "$k")"; done | jq -cSs . > "$L-fresh-exported-turns.json"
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
    "$B" gate0b-replay --unit claude-476 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
    jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and ((.gpu.gates_checked == true and .gpu.heads == 4) or $nogate)' --argjson nogate "$([[ $A == nokv ]] && echo true || echo false)" "$R" > /dev/null \
      || { echo "[$A $S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
    if [[ $A == s2000 && "$(jq -r .replay_digest "$R")" != "${WANT[$S]}" ]]; then
      echo "[$A $S] THE DIGEST IS NOT claude-474's" >&2; exit 11; fi
    bash "$SCORE" "$A" "$A.uorbfy04" "$A-$S-client" "${DATA[$S]}" "$S"
    jq -c ".replies | $quad" "$A-$S-client/score.json" > "$A-$S-client-replies.json"
    jq -c ".conversations | $quad" "$R" > "$A-$S-replay-replies.json"
    cmp -s "$A-$S-client-replies.json" "$A-$S-replay-replies.json" || { echo "[$A $S] CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
    if [[ "$(jq -c "$CK" "$A-$S-client/score.json")" != "$(jq -c "$CK" "$R")" ]] || ! jq -e '.fact_turns == 64' "$R" > /dev/null; then
      echo "[$A $S] CLIENT AND REPLAY COUNTS DIFFER OR THE SET IS NOT 64 TURNS" >&2; exit 7; fi
    if [[ $A == s2000-ablated ]] && ! jq -e '.copy_gate.frame_step_mean_g == 0 and (.copy_gate.fact_step_mean_g == 0 or .copy_gate.fact_step_mean_g == null)' "$R" > /dev/null; then
      echo "[$A $S] THE ABLATED GATE IS NOT 0: $(jq -c .copy_gate "$R")" >&2; exit 8; fi
  done
  fresh "$A" "$A.uorbfy04"
}

cp "$R474/kv4-s2000.uorbfy04" s2000.uorbfy04
"$B" gate0b-ablate --target copy --ckpt s2000.uorbfy04 --out s2000-ablated.uorbfy04
cp "$R466/nokv.uorbfy04" .
sha256sum ./*.uorbfy04 > artifacts.sha256
ARMS="s2000 s2000-ablated nokv"
for A in $ARMS; do score "$A"; done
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
    asked: (map(.asked) | add), other: (map(.other) | add), ack: (map(.ack) | add), neither: (map(.neither) | add)}))}' "$A-fresh-wording.json"
done | jq -s . > wording.json
jq '
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  {s2000: {P: v("s2000"; "P"; "fact_hits"), Q: v("s2000"; "Q"; "fact_hits"), pairs: v("s2000"; "m2-fresh256"; "pairs"),
     complete: v("s2000"; "m2-fresh256"; "complete"), role_swapped: v("s2000"; "m2-fresh256"; "role_swapped_complete"),
     no_memory: v("s2000"; "m2-fresh256"; "no_memory_complete")},
   ablated: {P: v("s2000-ablated"; "P"; "fact_hits"), Q: v("s2000-ablated"; "Q"; "fact_hits"),
     pairs: v("s2000-ablated"; "m2-fresh256"; "pairs"), complete: v("s2000-ablated"; "m2-fresh256"; "complete")},
   nokv: {P: v("nokv"; "P"; "fact_hits"), Q: v("nokv"; "Q"; "fact_hits"),
     pairs: v("nokv"; "m2-fresh256"; "pairs"), complete: v("nokv"; "m2-fresh256"; "complete")}}
  | if ([.[][]] | all(type == "number")) then . else error("a control input is not a number") end
  | . + {CONTROLS_ZERO: ([.ablated[], .nokv[]] | all(. == 0)), s2000_digests_equal_474: true,
         client_equals_replay: "all scored rows", replay_diffs_wick: 0, M1: "pending (laptop)"}' summary.json > controls.json
cat controls.json
sha256sum ./*.json > reports.sha256
echo "GATE0O_CONTROLS_DONE $(date -u +%FT%TZ)"
