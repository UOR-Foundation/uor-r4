#!/usr/bin/env bash
# [claude] claude-466 on Wick: (1) the ordinary client takes the m2-fresh256 per-turn histories
# and matches the replay on every case (claude-464's kv-ptr-adv file); (2) kv-ptr-adv and nokv
# trained from f0 on the varied-wording dialogs (gate0f-data) with claude-464's recipe, unchanged;
# kv-ptr-adv ablated (copy gate g = 0); all three scored on P, Q and m2-fresh256 through the replay
# (--gpu) and the ordinary client.
# Fails closed: any input off its pin; any GPU token, read or gate diff; any client error; any
# client/replay difference in reply text or stop; arms trained on different batch orders; a
# kv-ptr-adv file without the advance flag; an ablated gate that is not 0; a set of the wrong size.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Optional UOR_466_TRAINED_RUN reuses its two trained arms. Needs UOR_466_BIN (CUDA build of this
# branch), UOR_462_CHAT (uor-chat of this branch), UOR_462_TOKENIZER, UOR_462_F0, UOR_466_DATA
# (the gate0f-data file), UOR_466_PANEL (the folder holding the m2-fresh256 inputs.json and
# labels.json), UOR_464_RUN (the claude-464 run folder).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_466_BIN:?}; T=${UOR_462_TOKENIZER:?}; F0=${UOR_462_F0:?}; : "${UOR_462_CHAT:?}"
DIALOGS=${UOR_466_DATA:?}; PANEL=${UOR_466_PANEL:?}; R464=${UOR_464_RUN:?}
E="$HERE/../.."
SCORE="$E/claude-462/gate0e/score.sh"
FRESH="$HERE/fresh-client.sh"
declare -A DATA=([P]="$E/claude-461/gate0d/data.json" [Q]="$E/claude-462/gate0e/data.json")
SETS="P Q"
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
for pair in "$F0 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$DIALOGS 473efa7bd2c097e51c5781c99db62be2d9a642240d6a2da73af5fb687997ff50" \
            "${DATA[P]} 71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96" \
            "${DATA[Q]} 49ba139f222e304b14e6fd5611cc681fa3db7cf1dfa9823956c36e29abdfc11f" \
            "$SCORE 1bf6cd0a62fb40152d0d87c1f4c8f68a56f5731938c4c8aab3f4c0c4306e3b74" \
            "$PANEL/inputs.json 1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a" \
            "$PANEL/labels.json 3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be" \
            "$R464/kv-ptr-adv.uorbfy04 9485aacfe336846284fc567d261f6d48dd1edbf483ae1989e168e8732e0128f9"; do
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
  "$B" fresh256-replay --unit claude-466 --ckpt "$C" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$R" --conv-dir "$L-fresh-conv" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$R" > /dev/null \
    || { echo "[$L fresh] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  jq -e '.arms.active.rows == 256' "$R" > /dev/null || { echo "[$L fresh] not 256 rows" >&2; exit 7; }
  # FIT fix: the exported conversations must be the panel's own turns, decoded independently of
  # the replay from inputs.json's token ids (byte-level vocabulary; Ġ is a space): every context
  # segment as a user turn, then the query, in order.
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

echo "=== step 1: client parity on m2-fresh256 with claude-464 kv-ptr-adv $(date -u +%FT%TZ)"
fresh c464-kv-ptr-adv "$R464/kv-ptr-adv.uorbfy04"

if [[ -n "${UOR_466_TRAINED_RUN:-}" ]]; then
  # Resume (run1 stopped at an instrument check after both arms trained): reuse the two trained
  # files and their train reports byte-identical from that sealed folder, each checked against the
  # checkpoint sha its own train report records; nothing is written back into it (L-002).
  for ARM in kv-ptr-adv nokv; do
    echo "=== reuse trained $ARM from $UOR_466_TRAINED_RUN $(date -u +%FT%TZ)"
    cp "$UOR_466_TRAINED_RUN/$ARM.uorbfy04" "$UOR_466_TRAINED_RUN/$ARM-train.json" .
    [[ "$(sha256sum "$ARM.uorbfy04" | cut -c1-64)" == "$(jq -r .checkpoint_sha256 "$ARM-train.json")" ]] \
      || { echo "REUSED $ARM IS NOT THE FILE ITS TRAIN REPORT NAMES" >&2; exit 4; }
    jq -e --arg d "$(sha256sum "$DIALOGS" | cut -c1-64)" '.data_sha256 == $d and .steps == 2000 and .unit == "claude-466"' "$ARM-train.json" > /dev/null \
      || { echo "REUSED $ARM WAS NOT TRAINED ON THIS DATA AND RECIPE" >&2; exit 4; }
  done
else
for ARM in kv-ptr-adv nokv; do
  echo "=== train $ARM $(date -u +%FT%TZ)"
  "$B" gate0b-train --unit claude-466 --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
    --dialogs "$DIALOGS" --tokenizer "$T" --arm "$ARM" --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 \
    --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --out-ckpt "$ARM.uorbfy04" --out-report "$ARM-train.json"
done
fi
[[ "$(jq -r .batch_order_sha256 kv-ptr-adv-train.json)" == "$(jq -r .batch_order_sha256 nokv-train.json)" ]] \
  || { echo "THE ARMS TRAINED ON DIFFERENT BATCH ORDERS" >&2; exit 4; }
jq -e '.copy_pointer.dim > 0 and .copy_pointer.advance == true' kv-ptr-adv-train.json > /dev/null || { echo "kv-ptr-adv trained without the advancing copy" >&2; exit 4; }
"$B" gate0b-ablate --target copy --ckpt kv-ptr-adv.uorbfy04 --out kv-ptr-adv-ablated.uorbfy04
sha256sum ./*.uorbfy04 > artifacts.sha256

quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
CK='[.fact_turns, .fact_hits, .fact_pairs_both_exact, .partner_hits]'
for A in kv-ptr-adv kv-ptr-adv-ablated nokv; do
  for S in $SETS; do
    echo "=== score $A $S $(date -u +%FT%TZ)"
    R="$A-$S-replay.json"
    "$B" gate0b-replay --unit claude-466 --split "$S" --ckpt "$A.uorbfy04" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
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
  for A in kv-ptr-adv kv-ptr-adv-ablated nokv; do for S in $SETS; do
    jq -c --arg a "$A" --arg s "$S" '{arm: $a, set: $s, fact_hits, fact_turns, value_copied, fact_pairs_both_exact,
      partner_hits, eos_count, digest: .replay_digest}' "$A-$S-replay.json"
  done; done
  for A in c464-kv-ptr-adv kv-ptr-adv kv-ptr-adv-ablated nokv; do
    jq -c --arg a "$A" '{arm: $a, set: "m2-fresh256", complete: .arms.active.complete,
      pairs: .arms.active.pairs_both_complete_distinct, eos: .arms.active.eos, value_in_reply: .arms.active.value_in_reply,
      no_memory_complete: .arms.no_memory.complete, role_swapped_complete: .arms.role_swapped.complete,
      decode_tok_per_s_x1000, digest: .replay_digest}' "$A-fresh-replay.json"
  done
} | jq -s . > summary.json
# SHEET.md section 4.
jq '
  def v(a; s; f): (map(select(.arm == a and .set == s))[0])[f];
  def arms(s; f): {adv: v("kv-ptr-adv"; s; f), ablated: v("kv-ptr-adv-ablated"; s; f), nokv: v("nokv"; s; f)};
  arms("P"; "fact_hits") as $p | arms("Q"; "fact_hits") as $q | arms("m2-fresh256"; "complete") as $m |
  arms("m2-fresh256"; "pairs") as $mp | arms("m2-fresh256"; "no_memory_complete") as $mn |
  if ([$p, $q, $m, $mp, $mn] | map(.[]) | all(type == "number")) then . else error("a verdict input is not a number") end |
  {P_exact: $p, Q_exact: $q, m2_complete: $m, m2_pairs: $mp, m2_no_memory_complete: $mn,
   before_c464_m2_complete: v("c464-kv-ptr-adv"; "m2-fresh256"; "complete"),
   ablation_drop: {P: ($p.adv - $p.ablated), Q: ($q.adv - $q.ablated), m2: ($m.adv - $m.ablated)},
   over_nokv: {P: ($p.adv - $p.nokv), Q: ($q.adv - $q.nokv), m2: ($m.adv - $m.nokv)},
   H1_prose: (($p.adv >= 16 and $p.adv - $p.ablated >= 8) or ($q.adv >= 16 and $q.adv - $q.ablated >= 8)),
   H2_m2: ($m.adv >= 26 and $m.adv - $m.ablated >= 13 and $mn.adv <= 2),
   M2_bar_52_pairs: ($mp.adv >= 52),
   client_equals_replay: "all scored rows", replay_diffs_wick: 0, m1_digest: "pending"}' summary.json > verdict.json
cat verdict.json
sha256sum ./*.json > reports.sha256
echo "GATE0F_RUN_DONE $(date -u +%FT%TZ)"
