#!/usr/bin/env bash
set -euo pipefail
[[ $# == 5 ]] || { echo 'usage: verify.sh RUN_ROOT GO_SHA FRESH_PANEL_BINARY PERMUTATION_SOURCE NEW_VERIFICATION_DIR' >&2; exit 2; }
r=$1
go=$r/release-v1/GO.json
grade=$3
perm=$4
new=$5
here=$(cd "$(dirname "$0")" && pwd)
sha(){ sha256sum "$1" | cut -d' ' -f1; }
pinpath(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
[[ $(sha "$go") == "$2" && $(cat "$r/run-v1/exit-code") == 0 ]]
jq -er '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$r/run-v1"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c ../run-v1-members.sha256)
panel=$(dirname "$(pinpath truth)")
mkdir "$new"
"$grade" grade "$panel" 32 "$r/run-v1/frozen/ordinary" "$r/run-v1/repeated/ordinary" "$r/run-v1/diverse/ordinary" "$new/grade.json"
cmp "$r/run-v1/grade.json" "$new/grade.json"
jq -f "$here/summary.jq" "$new/grade.json" > "$new/ordinary.json"
for arm in frozen repeated diverse; do
  armroot=$r/run-v1/$arm
  checkpoint=$(pinpath parent)
  if [[ $arm != frozen ]]; then checkpoint=$armroot/fit/checkpoint.bin; fi
  model_sha=$(sha "$checkpoint")
  jq -e --arg ck "$model_sha" '.checkpoint_sha256==$ck and .rows==64 and .stock_self_fed_cuda_matches' "$armroot/parity.json" >/dev/null
  jq -e --arg ck "$model_sha" '.checkpoint_sha256==$ck' "$armroot/ordinary/manifest.json" >/dev/null
  bash "$here/diagnose.sh" "$r/run-v1" "$panel" "$perm" "$arm" "$new/$arm.json"
done
jq -s . "$new/frozen.json" "$new/repeated.json" "$new/diverse.json" > "$new/elections.json"
