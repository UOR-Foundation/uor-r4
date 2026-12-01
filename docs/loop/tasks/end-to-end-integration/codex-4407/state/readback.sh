#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: readback.sh SEALED_RUN SEALED_EVAL_PANEL NEW_REPORT' >&2; exit 2; }
run=$1
panel=$2
new=$3
src=$(dirname "$0")
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }

[[ ! -e $new && $(cat "$run/exit-code") == 0 ]]
(cd "$run"; sha256sum --quiet --strict -c SEALED; sha256sum --quiet --strict -c "../$(basename "$run")-members.sha256")
(cd "$panel"; sha256sum --quiet --strict -c SEALED; sha256sum --quiet --strict -c members.sha256)

captures=()
for arm in frozen repeated diverse; do
 dir=$run/$arm
 captures+=(--slurpfile "${arm}_f" "$dir/conditional/features.jsonl"
   --slurpfile "${arm}_t" "$dir/conditional/teacher.json"
   --slurpfile "${arm}_o" "$dir/ordinary/capture.jsonl"
   --arg "${arm}_feature_sha" "$(sha "$dir/conditional/features.jsonl")"
   --arg "${arm}_checkpoint_sha" "$(jq -er .checkpoint_sha256 "$dir/ordinary/manifest.json")")
done
result=$(jq -n "${captures[@]}" --slurpfile truth "$panel/truth.json" \
 --slurpfile projection "$panel/projection.json" --slurpfile requests "$panel/blind.jsonl" \
 --slurpfile joins "$panel/joins.jsonl" --arg projection_sha "$(sha "$panel/projection.json")" \
 --arg run_seal "$(sha "$run/SEALED")" --arg panel_seal "$(sha "$panel/SEALED")" \
 --arg source_sha "$(sha "$src/readback.jq")" -f "$src/readback.jq")
(set -C; printf '%s\n' "$result" > "$new")
