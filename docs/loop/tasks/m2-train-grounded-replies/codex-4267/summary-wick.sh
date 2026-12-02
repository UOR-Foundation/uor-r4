#!/usr/bin/env bash
# Compact complete denominators and costs from the sealed ordinary captures.
set -euo pipefail
ordinary=$(realpath "${1:?ordinary run}")
out=$(realpath -m "${2:?new receipt directory}")
recipe=$(realpath "$(dirname "$0")")
test -s "$ordinary/complete.utc"
mkdir "$out"
for arm in stock original legacy legacy-admit; do
    held="$ordinary/grade/$arm/held"
    controls="$ordinary/grade/$arm"
    for cohort in held regress stops; do
        (cd "$controls/$cohort" && sha256sum --strict --quiet -c grade.sha256)
    done
    jq -e -n --slurpfile before "$ordinary/grade/legacy/held/rows.json" --slurpfile after "$held/rows.json" \
        -f "$recipe/first-errors.jq" > "$out/legacy-$arm-movements.json"
    jq -en --arg arm "$arm" --slurpfile rows "$held/rows.json" --slurpfile moves "$out/legacy-$arm-movements.json" \
        --slurpfile stats "$held/summary.json" --slurpfile cost "$held/plain-cost.json" \
        --argjson wall_ns "$(cat "$held/capture-wall-ns.txt")" \
        --slurpfile regress "$controls/regress/summary.json" --slurpfile stops "$controls/stops/summary.json" '
      def count($r; f): [$r[]|select(f)]|length;
      def paired($r;$k): [$r[]|select(.[$k]!=null)]|group_by(.[$k]) as $g |
        if ($g|length)!=128 or any($g[]; length!=2) then error("incomplete pairs") else
          {issued:($g|length),exact:count($g;all(.[];.returned.exact)),
           authenticated:count($g;all(.[];.returned.exact_authenticated))} end;
      def control: .overall|{issued:.returned.issued,reached:.turns_reached,
         first_exact:.first.exact,returned_exact:.returned.exact,retries};
      [$rows[0][]|select(.expected_admission=="take")] as $yes |
      [$rows[0][]|select(.expected_admission=="defer")] as $no |
      {arm:$arm,positive:$moves[0].work_after,negative_issued:($no|length),
       horizon_pairs:paired($yes;"pair"),role_pairs:paired($yes;"role_pair"),
       fourth_eos_all_cursors:count($yes;.returned.exact_authenticated and .returned.units[3].cursor_through_period==true),
       authenticated_third:count($yes;.returned.decision.eligible and .returned.decision.verified_period),
       taken_positive:count($yes;.admission.took_over),negative_takeovers:count($no;.admission.took_over),
       returned_to_parent_before_output:count($no;.admission.pre_output_deferral),
       explicit_negative_deferrals:count($no;.admission.explicit_zero_token_defer),
       fresh_retries_all:$stats[0].overall.retries,
       retention:($regress[0]|control),old_stops:($stops[0]|control),
       first_wrong_changes_from_legacy:$moves[0].changes,
       common_movements:($moves[0].movements[:8]),cost:$cost[0],held_capture_wall_s:($wall_ns/1000000000)}' > "$out/$arm.json"
done
jq -s '.' "$out"/{stock,original,legacy,legacy-admit}.json > "$out/arms.json"
jq 'del(.pairs)' "$ordinary/comparison/legacy-admit/held-admission-pairs.json" > "$out/admission-pairs.json"
(cd "$out" && sha256sum *.json > SHA256SUMS)
