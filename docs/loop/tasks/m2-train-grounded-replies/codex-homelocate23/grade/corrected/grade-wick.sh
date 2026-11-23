#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
results=$(realpath "${2:?raw results directory}")
out=${3:?grade output directory}
cd "$root/grade"
mkdir -p "$out"
out=$(realpath "$out")
test -z "$(ls -A "$out")"
stage=$(mktemp -d "$out/scored.XXXXXX")
sha256sum --strict -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256 capture-and-candidate.sha256 > "$stage/postrun-fit.check"
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > "$stage/postrun-raw.check"
test "$(wc -l < "$results/inputs.sha256")" -eq 7
cmp dispatch-inputs.sha256 <(head -n6 "$results/inputs.sha256")
cmp <(sha256sum "$root/grade/FIT.sha256") <(tail -n1 "$results/inputs.sha256")
arms=(prior supplied discovered job late)
cmp <(cut -c67- "$results/raw.sha256") <(printf '%s\n' "${arms[@]/%/.json}")
cmp "$results/prior.json" "$results/supplied.json"
printf '%s\n' 'All prior and rebuilt supplied control output bytes match.' > "$stage/baseline-parity.check"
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
} > "$stage/chronology.check"
args=()
for arm in "${arms[@]}"; do
  args+=(--slurpfile "$arm" "$results/$arm.json")
done
jq -ec "${args[@]}" -f score.jq packet.json > "$stage/joined.json" 2> "$stage/score.stderr"
jq -ce -f summary.jq "$stage/joined.json" > "$stage/summary.json"
jq -e '
  {rows,admitted_to_same_address,accepted_identical_complete_traces,accepted_trace_differences,
   job_rejections:(.locator.job.status|map(select(.value=="wrong_address").rows)|add // 0),
   job_generated:.locator.job.generated,
   passed_stop_control:(.by_terminal[]|select(.terminal=="stop").returned.arms.discovered.physical_exact),
   late_foil_visited:(.returned.arms.late.repair_event|map(select(.value=="wrong_address").rows)|add // 0),
   stop_total:(.by_terminal[]|select(.terminal=="stop").returned.rows),
   matched_pairs:.matched_pairs}
  | if (.stop_total|type)=="number" and .stop_total>0 and .passed_stop_control<=.stop_total then . else error("invalid stop denominator") end
' "$stage/summary.json" > "$stage/coverage.json"
cd "$out"
stable=(baseline-parity.check joined.json summary.json coverage.json)
for file in "${stable[@]}" chronology.check postrun-fit.check postrun-raw.check; do
  cp "$stage/$file" "$file"
done
sha256sum "${stable[@]}" > "$stage/READBACK.sha256"
sha256sum --strict -c "$stage/READBACK.sha256"
chmod a-w "${stable[@]}" "$stage/READBACK.sha256" chronology.check postrun-fit.check postrun-raw.check
ln "$stage/READBACK.sha256" READBACK.sha256
