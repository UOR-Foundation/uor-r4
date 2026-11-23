#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?sealed owned run}")
results=$(realpath "${2:?raw result directory}")
out=$(realpath "${3:?existing grade output directory}")
cd "$root/grade"
test ! -e "$out/READBACK.sha256"
work=$(mktemp -d "$out/repair.XXXXXX")
if [[ $# -eq 3 ]]; then
  if bash grade-wick.sh "$root" "$results" "$out" > "$work/sealed.stdout" 2> "$work/sealed.stderr"; then
    echo 'Sealed grade unexpectedly completed. Recovery is inapplicable.' >&2
    exit 1
  fi
  stage=$(sed -n 's/^jq: error (at \(.*\/scored\.[^/]*\)\/joined\.json:1): Cannot index array with string "ordinary_eos"$/\1/p' "$work/sealed.stderr")
else
  stage=$(realpath "${4:?existing sealed scoring stage}")
fi
[[ $(dirname "$stage") == "$out" && $(basename "$stage") == scored.* ]]
test -s "$stage/joined.json"
test ! -s "$stage/summary.json"
sha256sum --strict --quiet -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256
(cd "$results" && sha256sum --strict --quiet -c raw.sha256 inputs.sha256)
cmp dispatch-inputs.sha256 <(head -n5 "$results/inputs.sha256")
sed 's/^def num(\$test): \[\.\[\]|select(\$test)\]|length;$/def num(test): [.[]|select(test)]|length;/' \
  summary.jq | cmp - summary-repaired.jq
if cmp -s summary.jq summary-repaired.jq; then
  echo 'Expected exactly one literal change in counter binding.' >&2
  exit 1
fi
if jq -e -L . -f summary.jq "$stage/joined.json" > "$work/before.json" 2> "$work/before.stderr"; then
  echo 'Sealed summary did not reproduce the reported failure.' >&2
  exit 1
fi
grep -F 'Cannot index array with string "ordinary_eos"' "$work/before.stderr" > "$work/summary-recovery.check"
jq -esc -L . --slurpfile packet packet.json -f join.jq \
  "$stage"/{baseline,block,handoff,both,wrong,address}.json | cmp - "$stage/joined.json"
jq -e -L . -f summary-repaired.jq "$stage/joined.json" > "$work/summary.json"
jq -e '
  .controls | {crossed, preserved_passing, accepted_repeat, refused_same_token, stop, home, unresolved, unreached} |
  map_values(length) |
  if all(.[]; .>0) then . else error("Unexercised scored control: "+tostring) end
' "$stage/joined.json" > "$work/coverage.check"
sha256sum FIT.sha256 summary.jq summary-repaired.jq finish-grade-wick.sh "$stage/joined.json" \
  > "$work/summary-recovery.sha256"
printf '%s\n' 'Rebuilt joined grade matches pre-repair joined bytes. Only a jq aggregate predicate binding changed.' \
  >> "$work/summary-recovery.check"
cd "$out"
files=(chronology.check postrun-fit.check postrun-raw.check baseline-parity.check joined.json)
for file in "${files[@]}"; do
  test ! -e "$file"
  cp "$stage/$file" "$file"
done
promote=(summary.json coverage.check summary-recovery.check summary-recovery.sha256)
for file in "${promote[@]}"; do
  test ! -e "$file"
  cp "$work/$file" "$file"
done
sha256sum "${files[@]}" "${promote[@]}" > READBACK.sha256.pending
sha256sum --strict -c READBACK.sha256.pending
chmod a-w "${files[@]}" "${promote[@]}" READBACK.sha256.pending
mv -n READBACK.sha256.pending READBACK.sha256
test ! -e READBACK.sha256.pending
