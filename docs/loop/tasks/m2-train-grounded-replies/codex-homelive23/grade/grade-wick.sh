#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
results=$(realpath "${2:?raw results directory}")
out=$(realpath "${3:?existing empty grade output directory}")
cd "$root/grade"
test -d "$out"
test ! -e "$out/READBACK.sha256"
stage=$(mktemp -d "$out/scored.XXXXXX")
sha256sum --strict -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256 > "$stage/postrun-fit.check"
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > "$stage/postrun-raw.check"
test "$(wc -l < "$results/inputs.sha256")" -eq 6
cmp dispatch-inputs.sha256 <(head -n5 "$results/inputs.sha256")
cmp <(sha256sum "$root/grade/FIT.sha256") <(tail -n1 "$results/inputs.sha256")
cmp <(cut -c67- "$results/raw.sha256") <(printf '%s\n' prior.json baseline.json auth.json wrong.json)
cmp "$results/prior.json" "$results/baseline.json"
printf '%s\n' 'All prior and candidate baseline output bytes match.' > "$stage/baseline-parity.check"
{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in prior baseline auth wrong; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > "$stage/chronology.check"
jq -ec --slurpfile prior "$results/prior.json" --slurpfile baseline "$results/baseline.json" \
  --slurpfile auth "$results/auth.json" --slurpfile wrong "$results/wrong.json" \
  -f score.jq packet.json > "$stage/joined.json" 2> "$stage/score.stderr"
jq -e -f summary.jq "$stage/joined.json" > "$stage/summary.json"
jq -e '
  .coverage | .returned as $r |
  {returned:$r, empty_controls:[
      ["stop",$r.stop_baseline_exact],["passing_home",$r.passing_home],
      ["exhausted_home",$r.exhausted_home],["pair_auth_wrong",$r.paired_auth_wrong]
      | select(.[1]==0) | .[0]],
    stop_transitions_changed:$r.stop_transitions_changed,
    stop_regressions:$r.stop_auth_regressions,
    passing_home_regressions:$r.passing_home_auth_regressions} |
  . + {all_required_controls_exercised:(.empty_controls==[])}
' "$stage/summary.json" > "$stage/coverage.json"
cd "$out"
replay=(baseline-parity.check joined.json summary.json coverage.json)
for file in "${replay[@]}" chronology.check postrun-fit.check postrun-raw.check; do
  test ! -e "$file"
  cp "$stage/$file" "$file"
done
sha256sum "${replay[@]}" > READBACK.sha256
sha256sum --strict -c READBACK.sha256
chmod a-w "${replay[@]}" READBACK.sha256 chronology.check postrun-fit.check postrun-raw.check
