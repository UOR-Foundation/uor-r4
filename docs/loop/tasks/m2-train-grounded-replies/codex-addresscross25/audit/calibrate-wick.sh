#!/usr/bin/env bash
set -euo pipefail
umask 077

run=$(realpath "${1:?Wick study root with signed controls}")
output=$(realpath -m "${2:?new audit-control directory}")
recipe=$(realpath "$(dirname "$0")")
panel="$run/panel/frozen"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
for anchor in anchor.ordinary anchor.correct; do
    (cd "$run/$anchor" && sha256sum --strict --quiet -c anchor.sha256)
done
mkdir "$output"
sha256sum "$panel/freeze.sha256" "$run"/anchor.{ordinary,correct}/anchor.sha256 \
    "$recipe"/{calibrate-wick.sh,row.jq,summary.jq} > "$output/input.sha256"

for control in ordinary correct; do
    if [[ $control == ordinary ]]; then arm=stock; else arm=baseline; fi
    for cohort in fresh regress historical; do
        sites=/dev/null
        if [[ $cohort == fresh ]]; then sites="$panel/fresh/address-loci.json"; fi
        directory="$run/anchor.$control/$cohort.raw"
        (cd "$directory" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        jq -ce --arg group "$cohort" --arg arm "$arm" --slurpfile references "$panel/$cohort/reference.json" \
            --slurpfile sites "$sites" -f "$recipe/row.jq" "$directory/trace/"*.json
    done
done > "$output/signed-rows.jsonl"
jq -se '
    if length != 296 then error("signed transcript census") else
      group_by([.cohort,.arm,.declaration_order_label,.completion]) |
      map(.[0] as $row | ($row|{arm,cohort,declaration_order_label,completion}) +
        {n:length, first_exact:([.[]|select(.first.exact)]|length),
         returned_exact:([.[]|select(.[.returned].exact)]|length), retries:([.[]|select(.retry!=null)]|length),
         first_off_target_releases:([.[]|.first.events[].release|
            select(.!=null and (.prefix_exact==false or .job_source_correct==false or .home_source_correct==false))]|length)})
    end
' "$output/signed-rows.jsonl" > "$output/signed-census.json"

# Positive and deliberately damaged controls for the aggregation and parity checks.
jq -ce '
    select(.arm=="stock") | ["stock","baseline","native-native","native-generated","native-wrong-user",
      "question-native","question-generated","question-wrong-user","declaration-native","declaration-generated",
      "declaration-wrong-user"][] as $arm | .arm=$arm
' "$output/signed-rows.jsonl" > "$output/synthetic.jsonl"
jq -se -f "$recipe/summary.jq" "$output/synthetic.jsonl" | jq -e '
    .rows==1628 and (.arms|length)==33 and all(.parity[]; .failures==[])
    and all(.arms[]|select(.cohort=="fresh"); .overall.first.pairs==64 and .overall.returned.pairs==64)
' > "$output/synthetic-positive.check"
jq -c '
    if .arm=="native-wrong-user" and .cohort=="historical" then .first.words[0][21]=7
    else . end
' "$output/synthetic.jsonl" | jq -se -f "$recipe/summary.jq" | jq -e '
    [.parity[] | select(.failures!=[]) | {cohort,arm,n:(.failures|length)}] ==
      [{cohort:"historical",arm:"native-wrong-user",n:4}]
' > "$output/synthetic-wrong-address.check"
(cd "$output" && sha256sum input.sha256 signed-{rows.jsonl,census.json} synthetic.jsonl synthetic-*.check > calibration.sha256)
