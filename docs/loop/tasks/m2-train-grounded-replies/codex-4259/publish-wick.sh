#!/usr/bin/env bash
set -euo pipefail
cd "$(realpath "${1:?reconciled study}")"
(cd reconciliation && sha256sum --strict --quiet -c agreement.sha256)
mkdir published
cp results/counts.tsv reconciliation/totals.json published/
cp reconciliation/*-vs-*.json published/
printf 'arm\tscript\tpair\torder\trequest\twording\tfact\tattempt\tretried\tsteps\ttermination\texact\terror_offset\texpected_id\temitted_id\texpected_piece\temitted_piece\treason\teffective_source\tphysical_source\tcopy_candidate_source\tcopy_candidate_id\n' > published/fresh-errors.tsv
printf 'arm\tscript\tpair\torder\trequest\tattempt\tjob_entry\tuser_job_span\trival_home_address\tentry_offset\tentry_decision\tentry_reason\tentry_candidate\tentry_nominal_source\tentry_proposed\tentry_selected\tjob_first_effective\tjob_first_lower_selected\tjob_effective_addresses\tjob_physical_addresses\tjob_effective_to_period\tjob_physical_to_period\trelease_offset\trelease_policy\trelease_decision\trelease_reason\tthird_generated_period\trelease_nominal_id\trelease_nominal_source\trelease_selected_id\trelease_selected_source\tboundary_emitted\tboundary_effective\tboundary_physical\tfourth_value_entry\tfourth_value_addresses\tfourth_effective_to_period\n' > published/fresh-addresses.tsv
for cases in results/fresh/*.cases.jsonl; do
    arm=${cases##*/}; arm=${arm%.cases.jsonl}
    for kind in errors addresses; do
        jq -r --arg arm "$arm" --arg kind "$kind" -f export.jq "$cases" >> "published/fresh-$kind.tsv"
    done
    jq -c --arg arm "$arm" --slurpfile refs panel/frozen/fresh/reference.json '
        $refs[0][0].wording as $s | select(.fact==0 and .wording==$s) | {arm:$arm,id,order,completion,expected_text,
            retry,first,returned}' "$cases" >> published/examples.jsonl
done
test "$(wc -l < published/fresh-errors.tsv)" -eq 2817
test "$(wc -l < published/fresh-addresses.tsv)" -eq 2817
test "$(wc -l < published/examples.jsonl)" -eq 44
jq '{rows,identity,signed_identity,no_op,
     failures:{history:(.earlier_history_failures|length),no_op:(.no_op_failures|length),
        source:(.source_isolation_failures|length),release:(.release_isolation_failures|length)},
     arms:[.arms[]|{cohort,arm,overall}]}' audit/summary.json > published/independent-summary.json
(cd published && sha256sum * > published.sha256)
