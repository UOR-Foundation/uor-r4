#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: readback.sh SEALED_RUN SEALED_TRAIN SEALED_EVAL PINNED_4404_OBSERVATION NEW_REPORT' >&2; exit 2; }
run=$1
train=$2
eval_panel=$3
perm=$4
new=$5
src=$(dirname "$0")
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }

[[ ! -e $new && $(cat "$run/exit-code") == 0 ]]
(cd "$run"; sha256sum --quiet --strict -c SEALED; sha256sum --quiet --strict -c "../$(basename "$run")-members.sha256")
for packet in "$train" "$eval_panel"; do
 (cd "$packet"; sha256sum --quiet --strict -c SEALED; sha256sum --quiet --strict -c members.sha256)
done
[[ $(sha "$perm") == fc708151b1d40de01bc9e010dfa688c3fe34a7bc03b3aa22d397ed52ab307431 ]]
captures=()
for arm in frozen single crossed; do
 dir=$run/$arm
 captures+=(--slurpfile "${arm}_f" "$dir/conditional/features.jsonl"
   --slurpfile "${arm}_t" "$dir/conditional/teacher.json"
   --slurpfile "${arm}_o" "$dir/ordinary/capture.jsonl"
   --arg "${arm}_sha" "$(sha "$dir/conditional/features.jsonl")")
done
result=$(jq -n "${captures[@]}" --slurpfile truth "$eval_panel/truth.json" --slurpfile joins "$eval_panel/joins.jsonl" \
 --slurpfile train "$run/train/features.jsonl" --slurpfile permutation "$perm" \
 --slurpfile train_requests "$train/blind.jsonl" --slurpfile eval_requests "$eval_panel/blind.jsonl" \
 --slurpfile single_s <(sed -n '1p;$p' "$run/single/fit/sweeps.jsonl") \
 --slurpfile crossed_s <(sed -n '1p;$p' "$run/crossed/fit/sweeps.jsonl") \
 --arg projection_sha "$(sha "$eval_panel/projection.json")" --arg run_seal "$(sha "$run/SEALED")" \
 --arg eval_seal "$(sha "$eval_panel/SEALED")" --arg train_seal "$(sha "$train/SEALED")" \
 --arg source_sha "$(sha "$src/readback.jq")" -f "$src/readback.jq")
(set -C; printf '%s\n' "$result" > "$new")
