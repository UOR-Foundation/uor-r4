#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
results=$(realpath "${2:?raw result directory}")
out=$(realpath "${3:?existing grade output directory}")
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
test -d "$out"
test ! -e "$out/READBACK.sha256"
stage=$(mktemp -d "$out/scored.XXXXXX")
sha256sum --strict -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256 > "$stage/postrun-fit.check"
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > "$stage/postrun-raw.check"
cmp dispatch-inputs.sha256 <(head -n5 "$results/inputs.sha256")
cmp "$results/prior.json" "$results/baseline.json"
printf '%s\n' 'All prior and baseline output bytes match.' > "$stage/baseline-parity.check"
arms=(baseline block handoff both wrong address)
{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in prior "${arms[@]}"; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > "$stage/chronology.check"
files=()
pids=()
for arm in "${arms[@]}"; do
  files+=("$stage/$arm.json")
  jq -ec -L . --arg arm "$arm" --slurpfile packet packet.json --slurpfile pieces "$pieces" \
    -f score.jq "$results/$arm.json" > "$stage/$arm.json" 2>"$stage/$arm.stderr" &
  pids+=("$!")
done
for pid in "${pids[@]}"; do
  if ! wait "$pid"; then
    cat "$stage/"*.stderr >&2
    exit 1
  fi
done
jq -esc -L . --slurpfile packet packet.json -f join.jq "${files[@]}" > "$stage/joined.json"
jq -e -L . -f summary.jq "$stage/joined.json" > "$stage/summary.json"
jq -e '
  .controls | {crossed, preserved_passing, accepted_repeat, refused_same_token, stop, home, unresolved, unreached} |
  map_values(length) |
  if all(.[]; .>0) then . else error("Unexercised scored control: "+tostring) end
' "$stage/joined.json" > "$stage/coverage.check"
cd "$out"
files=(chronology.check postrun-fit.check postrun-raw.check baseline-parity.check joined.json summary.json coverage.check)
for file in "${files[@]}"; do
  test ! -e "$file"
  cp "$stage/$file" "$file"
done
sha256sum "${files[@]}" > READBACK.sha256
sha256sum --strict -c READBACK.sha256
chmod a-w "${files[@]}" READBACK.sha256
