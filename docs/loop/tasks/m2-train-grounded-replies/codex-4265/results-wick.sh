#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick study directory}")
out=$(realpath -m "${2:?new compact results directory}")
mkdir "$out"
cd "$run"
test -s identity/ordinary-complete.utc
(cd readback && sha256sum --strict --quiet -c readback.sha256)
(cd device-replay && sha256sum --strict --quiet -c replay.sha256)
cp trained/train.json prefit/prefit.json "$out"
cp preflight/vast/gpu.csv "$out/fit-gpu.csv"
printf '%s\n' $'cohort\tarm\tissued\tfirst_exact\treturned_exact\texact_with_cursors\texact_action_pairs\tissued_action_pairs\texact_role_pairs\tissued_role_pairs\tcorrect_openers\treached_third\tcorrect_action_at_third\tfourth_cursor_released\tfourth_exact_source_eos\tany_equal_id_rival\tEOS\tcap\tretries\tfirst_steps\treturned_steps\texecuted_second_steps\tcold_plain_sum_seconds\tcold_plain_max_RSS_KiB' > "$out/counts.tsv"
printf '%s\n' $'cohort\tarm\tid\twording\tfact_order\trequested_order\tcompletion\tfirst_error_offset\tfirst_expected\tfirst_actual\treturned_error_offset\treturned_expected\treturned_actual\texact\tretry\texecuted_steps\tturns_reached\tfirst_turn_stop' > "$out/first-errors.tsv"
for c in held role-order regress stops prior; do
    cp "readback/$c.contrasts.json" "$out/$c.contrasts.json"
    cp "device-replay/$c/replay.json" "$out/$c.gpu.json"
    for a in stock token joint; do
        g="grades/$a/$c"
        (cd "$g" && sha256sum --strict --quiet -c grade.sha256)
        jq -en --arg c "$c" --arg a "$a" --slurpfile canonical "$g/rows.json" \
            --slurpfile ind "readback/$c.$a.rows.jsonl" '
            INDEX($ind[];.id) as $map | $canonical[0] |
            length==($ind|length) and all(.[]; . as $r | $map[.id] as $s |
               $r.reached==($s.turns==2) and ($r.first.exact//false)==$s.first_exact and
               ($r.returned.exact//false)==$s.exact and
               ($r.reached or ($s.returned_wrong.reason=="no_second_turn" and $r.first==null and $r.returned==null)) and
               $r.first.first_error.offset==$s.first_wrong.offset and
               $r.first.first_error.actual==$s.first_wrong.emitted and
               $r.first.first_error.expected==$s.first_wrong.expected and
               $r.returned.first_error.offset==$s.returned_wrong.offset and
               $r.returned.first_error.actual==$s.returned_wrong.emitted and
               $r.returned.first_error.expected==$s.returned_wrong.expected and
               $r.retry==($s.retries==1) and ($r.first.steps//0)==$s.first_steps and
               ($r.returned.steps//0)==$s.returned_steps and
               all(range(0;($s.spans|length)); . as $i |
                   $r.returned.units[$i].sourced_through_period==$s.spans[$i].physically_complete and
                   $r.returned.units[$i].cursor_through_period==$s.spans[$i].cursor_complete))' > "$out/$c.$a.agreed"
        jq -nr --arg c "$c" --arg a "$a" --slurpfile grade "$g/summary.json" \
            --slurpfile ind "readback/$c.$a.summary.json" --slurpfile cost "$g/plain-cost.json" '
            $grade[0].overall as $s | $s.returned as $r |
            [$c,$a,$r.issued,$s.first.exact,$r.exact,$r.exact_with_cursors,
             $r.action_pairs.passed,$r.action_pairs.issued,$r.requested_order_pairs.passed,
             $r.requested_order_pairs.issued,$r.first_role_correct,$r.third_period_verified,
             $r.action_at_third,$r.fourth_cursor_released,$r.fourth_exact_through_eos_with_source,
             $r.equal_id_wrong_address,$r.raw_eos,$r.raw_token_cap,$s.retries,
             $s.first.reply_steps,$r.reply_steps,$ind[0].totals.executed_steps,
             (($cost[0].elapsed_sum_s*100|round)/100),$cost[0].maxrss_kib]|@tsv' >> "$out/counts.tsv"
        jq -r --arg c "$c" --arg a "$a" '
           [$c,$a,.id,.wording,.order,.requested,.completion,.first_wrong.offset,.first_wrong.expected,
            .first_wrong.emitted,.returned_wrong.offset,.returned_wrong.expected,.returned_wrong.emitted,
            .exact,.retries,.executed_steps,.turns,.first_turn_stop]|@tsv' "readback/$c.$a.rows.jsonl" >> "$out/first-errors.tsv"
    done
done
(cd "$out" && sha256sum *.tsv *.json *.csv *.agreed > measurements.sha256)
