#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?sealed positive and negative Wick run}")
results=$(realpath "${2:?raw results directory}")
out=$(realpath -m "${3:?new grade output directory}")
mkdir "$out"
cd "$root/grade"
sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256 capture-and-writer.sha256 > "$out/postrun-fit.check"
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > "$out/postrun-raw.check"
test "$(wc -l < "$results/inputs.sha256")" -eq 8
cmp dispatch-inputs.sha256 <(head -n7 "$results/inputs.sha256")
cmp <(sha256sum "$root/grade/FIT.sha256") <(tail -n1 "$results/inputs.sha256")
arms=(prior-literal supplied literal relation literal-negative relation-negative)
cmp <(cut -c67- "$results/raw.sha256") <(printf '%s\n' "${arms[@]/%/.json}")
cmp "$results/prior-literal.json" "$results/literal.json"
printf '%s\n' 'Prior and rebuilt literal raw bytes match.' > "$out/literal-parity.check"
{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in "${arms[@]}"; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > "$out/chronology.check"
args=()
for arm in supplied literal relation literal-negative relation-negative; do
  args+=(--slurpfile "${arm//-/_}" "$results/$arm.json")
done
jq -ec "${args[@]}" -f score.jq packet.json > "$out/joined.json"
jq -e -f summary.jq "$out/joined.json" > "$out/summary.json"
cd "$out"
stable=(joined.json summary.json literal-parity.check)
sha256sum "${stable[@]}" > readback.tmp
sha256sum --strict -c readback.tmp
chmod a-w "${stable[@]}" *.check readback.tmp
mv readback.tmp READBACK.sha256
