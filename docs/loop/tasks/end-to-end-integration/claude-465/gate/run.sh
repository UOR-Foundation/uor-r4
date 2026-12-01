#!/usr/bin/env bash
# claude-465: re-score claude-464's kv-ptr-adv (unchanged) on M, W, P and Q through the replay with
# the cursor logged (--gpu), then classify every cut fact reply on W and M at its stop step
# (stops.jq). No training, no new checkpoint.
#
# Stops before any reading if: the checkpoint or an input is not the pinned file; a GPU token,
# read or gate diff; a replay digest, fact_hits or value_copied that differs from claude-464's
# summary; a cut reply whose stop step cannot be located; the cursor never fires on W.
#
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_465_BIN (the CUDA build of this
# branch), UOR_465_CKPT (claude-464's kv-ptr-adv.uorbfy04), UOR_465_TOKENIZER.
set -euo pipefail
RUN=${1:?usage: run.sh RUN_DIR}
HERE=$(cd "$(dirname "$0")" && pwd)
B=${UOR_465_BIN:?}; CKPT=${UOR_465_CKPT:?}; T=${UOR_465_TOKENIZER:?}
C464="$HERE/../../claude-464"
declare -A DATA=(
  [M]="$HERE/../../claude-461/gate0d/data.json"
  [W]="$HERE/../../claude-461/gate0d/data.json"
  [P]="$HERE/../../claude-461/gate0d/data.json"
  [Q]="$HERE/../../claude-462/gate0e/data.json"
)
SETS="W M P Q"
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
got=$(sha256sum "$CKPT" | cut -c1-64)
[[ $got == 9485aacfe336846284fc567d261f6d48dd1edbf483ae1989e168e8732e0128f9 ]] || { echo "ckpt sha $got is not claude-464's kv-ptr-adv" >&2; exit 2; }
got=$(sha256sum "$T" | cut -c1-64)
[[ $got == a9fb13f7* ]] || { echo "tokenizer sha $got is not the pinned file" >&2; exit 2; }
mkdir -p "$RUN"; cd "$RUN"
sha256sum "$CKPT" "$T" "${DATA[M]}" "${DATA[Q]}" "$HERE/run.sh" "$HERE/stops.jq" "$B" > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv

for S in $SETS; do
  R="kv-ptr-adv-$S-replay.json"
  "$B" gate0b-replay --unit claude-465 --split "$S" --ckpt "$CKPT" --data "${DATA[$S]}" --tokenizer "$T" --out "$R" --gpu
  jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0 and .gpu.gates_checked == true' "$R" > /dev/null \
    || { echo "[$S] GPU REPLAY DIFFERS: $(jq -c .gpu "$R")" >&2; exit 5; }
  got=$(jq -c '[.replay_digest, .fact_hits, .value_copied]' "$R")
  want=$(jq -c --arg s "$S" 'map(select(.arm == "kv-ptr-adv" and .set == $s))[0] | [.digest, .fact_hits, .value_copied]' "$C464/evidence/run1/summary.json")
  [[ $got == "$want" ]] || { echo "[$S] replay $got differs from claude-464 $want" >&2; exit 10; }
  echo "[$S] digest, fact_hits, value_copied equal claude-464's: $got; gpu diffs 0"
done
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv

live=$(jq '[.conversations[].fact_reads[].cursor | select(length > 0)] | length' kv-ptr-adv-W-replay.json)
[[ $live -gt 0 ]] || { echo "cursor never fires on W" >&2; exit 11; }
for S in W M; do
  jq -f "$HERE/stops.jq" "kv-ptr-adv-$S-replay.json" > "stops-$S.json"
  u=$(jq '[.rows[] | select(.class == "unlocated")] | length' "stops-$S.json")
  [[ $u -eq 0 ]] || { echo "[$S] $u cut replies with no located stop step" >&2; exit 12; }
done
# Instrument: the cut populations must be claude-464's (W 17 boundary + 13 mid-word; M 1 + 7).
pop=$(jq -sc 'map(.counts | map({(.kind): .n}) | add)' stops-W.json stops-M.json)
[[ $pop == '[{"cut_at_word_boundary":17,"cut_mid_word":13},{"cut_at_word_boundary":1,"cut_mid_word":7}]' ]] \
  || { echo "cut populations $pop differ from claude-464's miss-kinds" >&2; exit 13; }

# Decision on the W word-boundary stops (SHEET §4).
jq -n --slurpfile w stops-W.json --argjson live "$live" '
  ($w[0].counts | map(select(.kind == "cut_at_word_boundary"))[0]) as $b
  | ($b.classes.B_on_next // 0) as $on
  | (($b.classes.A_empty // 0) + ($b.classes.A_off // 0)) as $lost
  | {w_boundary_stops: $b.n, a_empty: ($b.classes.A_empty // 0), a_off: ($b.classes.A_off // 0),
     b_on_next: $on, b_gate_open: $b.b_gate_open, w_cursor_live_steps: $live,
     reading: (if $lost >= 12 then "A" elif $on >= 12 then "B" else "mixed" end),
     b_sub: (if $on >= 12 then (if $b.b_gate_open * 2 > $on then "gate open, head wins" else "gate closes" end) else null end)}' > verdict.json
cat verdict.json
