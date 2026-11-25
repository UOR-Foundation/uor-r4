#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new permanent panel root}")
bash "$recipe/prepare-wick.sh" "$panel"
cd "$panel"
cp -a "$recipe" ./recipe
mkdir oracle
for setname in fresh regress historical; do
    jq -er '.[].id | select(test("^((prior|current)-)?[0-9a-f]{64}$"))' "$setname/reference.json" > "$setname/runtime-ids.txt"
    test "$(wc -l < "$setname/runtime-ids.txt")" -eq "$(jq length "$setname/reference.json")"
    jq -er '.[] | [.id, (.turns|@json)] | @tsv' "$setname/reference.json" |
    while IFS=$'\t' read -r id turns; do
        jq -e --argjson turns "$turns" '. == {schema:"uor-r4.chat-script/1",
            turns:[$turns[]|{user:.}]}' "$setname/scripts/$id.json" >/dev/null
    done
    jq -ce --arg group "$setname" '
        map({id,correct:(if $group=="regress" or .completion=="stop" then "stop"
              elif .completion=="continue" then "repeat" else error("missing completion") end)}
          | .swapped=(if .correct=="stop" then "repeat" else "stop" end))' \
        "$setname/reference.json" > "oracle/$setname.json"
done
printf '%s\n' '148 scripts containing exactly two raw user strings' > runtime-inputs.check
bash recipe/controls-wick.sh grade-controls
date -u +%FT%T.%NZ > freeze.utc
sha256sum recipe/* build/{Cargo.toml,Cargo.lock,main.rs} build/target/release/post-home-ordinary-capture \
    {fresh,regress,historical}/{reference.json,runtime-ids.txt} {fresh,regress,historical}/scripts/*.json \
    fixed.sha256 novelty/* provenance/* grade-controls/* oracle/* anchor-executable.sha256 ./*.check freeze.utc > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
chmod a-w freeze.sha256 freeze.utc recipe/* {fresh,regress,historical}/{reference.json,runtime-ids.txt} \
    {fresh,regress,historical}/scripts/*.json fixed.sha256 novelty/* provenance/* grade-controls/* oracle/* \
    anchor-executable.sha256 ./*.check
sha256sum freeze.sha256
cat freeze.utc
