#!/usr/bin/env bash
set -euo pipefail
here=$(realpath "$(dirname "$0")"); r=$(realpath "${1:?root}"); out=$(realpath -m "${2:?new readback}")
mkdir "$out"; cd "$out"
jq -ef "$here/ordinary-loci.jq" --slurpfile raw "$r/ordinary/traces/roles-candidate/rows.jsonl" "$r/ordinary/panel/roles/reference.json" > role-openings.json
jq 'def n(f):map(select(f))|length; {
  by_role:(group_by(.role)|map({role:.[0].role,issued:length,first_job:n(.first.token==2997),returned_job:n(.retained.token==2997),
     returned_home_row_available:n(.retained.available_home|length>0),both_stored_literal:n(.retained.available_home!=[] and .retained.available_job>0),
     retried:n(.retry),winning_forms:(group_by(.retained.form)|map({form:.[0].retained.form,n:length}))})),
  same_active_form_lists:(group_by(.pair)|n(.[0].forms==.[1].forms)),pairs:(group_by(.pair)|length)}' role-openings.json > openings-summary.json
jq 'def n(f): map(select(f))|length; {issued:length,selected_original_is:n(.by_original_connector),
   original_value_entry:n(.entry.address==.job_start),reread_same_original_start:n(.entry.address==.job_start and .next.address==.job_start),
   repeat_same_token:n(.entry.token==.next.token),retained_first_offsets:(group_by(.wrong.at)|map({offset:.[0].wrong.at,n:length})),
   example:(.[0]|{job,home,job_start,job_period,stock,candidate,entry,next,wrong})}' "$r/ordinary/traces/long.addresses.json" > long-summary.json
for section in roles regress long; do
  jq -s 'map(. as $rows|{mode:.[0].mode,n:length,first_exact:map(select(.first_error==null))|length,
      returned_exact:map(select(.retained_error==null))|length,retries:map(select(.retry))|length,first_steps:map(.first_steps)|add,
      retry_steps:map(.retry_steps)|add,changed_retained:map(select(.changes>0))|length,
      first_errors:(group_by(.first_error.at)|map({offset:.[0].first_error.at,n:length})),
      returned:(group_by(.retained_error.at)|map({offset:.[0].retained_error.at,n:length}))})' \
    "$r/ordinary/traces/$section.stock.json" "$r/ordinary/traces/$section.candidate.json" > "$section.passes.json"
done
sha256sum *.json > loci.sha256
