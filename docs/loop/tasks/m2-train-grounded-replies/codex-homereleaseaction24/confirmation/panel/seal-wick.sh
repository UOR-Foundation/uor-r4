#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new permanent confirmation panel}")
order=$(realpath "${2:?registered supplemental order}")
bash "$recipe/prepare-wick.sh" "$panel" "$order"
cd "$panel"
cp -a "$recipe" ./recipe
mkdir oracle
for group in fresh regress historical abstain; do
    jq -er '.[].id | select(test("^((prior|current)-)?[0-9a-f]{64}$"))' \
        "$group/reference.json" > "$group/runtime-ids.txt"
    test "$(wc -l < "$group/runtime-ids.txt")" -eq "$(jq length "$group/reference.json")"
    jq -er '.[] | [.id, (.turns|@json)] | @tsv' "$group/reference.json" |
    while IFS=$'\t' read -r id turns; do
        jq -e --argjson turns "$turns" '. == {schema:"uor-r4.chat-script/1",
            turns:[$turns[]|{user:.}]}' "$group/scripts/$id.json" >/dev/null
    done
    if [[ $group == abstain ]]; then continue; fi
    jq -ce --arg group "$group" '
        map({id,correct:(if $group=="regress" or .completion=="stop" then "stop"
              elif .completion=="continue" then "repeat" else error("missing completion") end)}
          | .swapped=(if .correct=="stop" then "repeat" else "stop" end))' \
        "$group/reference.json" > "oracle/$group.json"
done
printf '%s\n' '180 scripts containing exactly two raw user strings; 32 abstention records without a reply target or oracle bit' \
    > runtime-inputs.check
bash recipe/controls-wick.sh grade-controls
date -u +%FT%T.%NZ > freeze.utc
sha256sum recipe/* build/{Cargo.toml,Cargo.lock,main.rs} build/target/release/post-home-ordinary-capture \
    {fresh,regress,historical,abstain}/{reference.json,runtime-ids.txt} \
    {fresh,regress,historical,abstain}/scripts/*.json \
    fixed.sha256 novelty/* provenance/* grade-controls/* oracle/* anchor-executable.sha256 ./*.check freeze.utc > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
chmod a-w freeze.sha256 freeze.utc recipe/* {fresh,regress,historical,abstain}/{reference.json,runtime-ids.txt} \
    {fresh,regress,historical,abstain}/scripts/*.json fixed.sha256 novelty/* provenance/* grade-controls/* oracle/* \
    anchor-executable.sha256 ./*.check
sha256sum freeze.sha256
cat freeze.utc
