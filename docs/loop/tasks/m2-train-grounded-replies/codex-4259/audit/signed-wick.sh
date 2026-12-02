#!/usr/bin/env bash
set -euo pipefail
umask 077

run=$(realpath "${1:?Wick run root}")
output=$(realpath -m "${2:?new audit-control directory}")
recipe=$(realpath "$(dirname "$0")")
panel="$run/panel/frozen"
mkdir "$output"
(cd "$run" && sha256sum --strict --quiet -c /dev/stdin) <<'MANIFEST'
0f78be156cfecee071d3f694003a8a198f9735315160c7d7cef22d10f6018b36  anchor.stock/anchor.sha256
bb9e4cdddab0361aeee2958506e534c381950af247788fb93dfe8294e965f7c2  anchor.recovered/anchor.sha256
3ceb410ae640c4a1b7f1f5be807626f257a073e05505d24eff1411b62570a3b9  panel/frozen/freeze.sha256
MANIFEST
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
for binding in stock:stock recovered:baseline; do
    anchor=${binding%:*}
    arm=${binding#*:}
    (cd "$run/anchor.$anchor" && sha256sum --strict --quiet -c anchor.sha256)
    for group in fresh regress stops; do
        input="$run/anchor.$anchor/$group.raw"
        (cd "$input" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        jq -nce -L "$recipe" --arg group "$group" --arg arm "$arm" --argjson signed_checked true \
            --slurpfile references "$panel/$group/reference.json" \
            -f "$recipe/grade.jq" "$input"/{plain,trace,replay}/*.json > "$output/$group.$arm.jsonl"
    done
done
jq -se '
  def n(criterion): [.[]|select(criterion)]|length;
  group_by([.cohort,.arm]) |
  map({cohort:.[0].cohort,arm:.[0].arm,conversations:length,
       first:n(.first.exact),returned:n(.[.returned].exact),
       returned_home:n(.completion=="home" and .[.returned].exact),
       returned_stop:n(.completion=="stop" and .[.returned].exact),
       returned_endings:([.[]|.[.returned].stop]|group_by(.)|map({kind:.[0],n:length})),
       retries:n(.retry!=null),first_original_third:n(.first.third_job.cursor_complete),
       returned_original_third:n(.[.returned].third_job.cursor_complete)})
' "$output/"*.jsonl > "$output/signed-census.json"
(cd "$output" && sha256sum signed-census.json *.jsonl > signed-audit.sha256)
