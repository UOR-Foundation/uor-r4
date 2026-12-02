#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new permanent panel root}")
prior=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-rolecursor
bash "$recipe/prepare-wick.sh" "$panel"
cd "$panel"
cp -a "$recipe" ./recipe
cp "$prior/panel/frozen/freeze.sha256" predecessor-freeze.sha256
cp "$prior/build/BINARY.sha256" anchor-executable.sha256
sha256sum --strict --quiet -c anchor-executable.sha256
for setname in fresh regress; do
    jq -er '.[] | [.id, (.turns|@json)] | @tsv' "$setname/reference.json" |
    while IFS=$'\t' read -r id turns; do
        jq -e --argjson turns "$turns" '. == {schema:"uor-r4.chat-script/1",
            turns:[$turns[]|{user:.}]}' "$setname/scripts/$id.json" >/dev/null
    done
done
printf '%s\n' '208 scripts containing exactly two raw user strings' > runtime-inputs.check
bash recipe/controls-wick.sh grade-controls
date -u +%FT%T.%NZ > freeze.utc
sha256sum recipe/* build/{Cargo.toml,Cargo.lock,main.rs} build/target/release/post-home-ordinary-capture \
    {fresh,regress}/reference.json {fresh,regress}/scripts/*.json fixed.sha256 novelty/* grade-controls/* \
    {predecessor-freeze,anchor-executable}.sha256 {design,regress,runtime-inputs}.check freeze.utc > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
chmod a-w freeze.sha256 freeze.utc recipe/* {fresh,regress}/reference.json {fresh,regress}/scripts/*.json \
    fixed.sha256 novelty/* grade-controls/* {predecessor-freeze,anchor-executable}.sha256 \
    {design,regress,runtime-inputs}.check
sha256sum freeze.sha256
cat freeze.utc
