#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new frozen confirmation panel on Wick}")
registration=$(realpath "${2:?registered supplemental ORDER on Wick}")
parent=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction/panel/frozen
mkdir "$panel"
cd "$panel"
test "$(findmnt -n -o FSTYPE --target .)" = zfs
mkdir build novelty provenance
printf '%s  %s\n' e83dd52da6a273ae39db44ea7a4a3be93dc2a96e4f6119763eefa29f53f786e1 \
    "$parent/freeze.sha256" > provenance/parent.sha256
sha256sum --strict --quiet -c provenance/parent.sha256
(cd "$parent" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256 anchor-executable.sha256)
cp "$parent/fixed.sha256" "$parent/anchor-executable.sha256" .
cp "$registration" provenance/ORDER.md
sha256sum "$registration" > provenance/registration.sha256
mapfile -t fixed < <(sed 's/.*  //' fixed.sha256)

cp "$parent/build"/{Cargo.toml,Cargo.lock} build/
{
    sed 's/^fn main() -> Result<()>/fn build_fresh() -> Result<()>/' "$recipe/targets.rs"
    cat "$recipe/abstain-targets.rs"
} > build/main.rs
(cd build && CARGO_BUILD_JOBS=4 "$HOME/.cargo/bin/cargo" build --quiet --release --locked --offline)
build/target/release/post-home-ordinary-capture "${fixed[2]}" "$recipe/design.json" .
jq -ef "$recipe/validate-design.jq" fresh/reference.json > design.check
jq -ef "$recipe/validate-abstain.jq" abstain/reference.json > abstain.check

for group in regress historical; do
    mkdir "$group"
    cp -a "$parent/$group"/{reference.json,scripts} "$group/"
    cmp "$parent/$group/reference.json" "$group/reference.json"
    diff -r "$parent/$group/scripts" "$group/scripts"
done
printf '%s  %s\n' e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce regress/reference.json \
    8f9fbef52136e7de89dd5fd65c1839d3ac5af28b646134b8729119573e1c2a48 historical/reference.json \
    > provenance/retained-targets.sha256
sha256sum --strict --quiet -c provenance/retained-targets.sha256
sha256sum "$parent"/{regress,historical}/scripts/*.json > provenance/retained-inputs.sha256

# The parent archive census contains the historical corpora and both earlier fresh studies.
# Add the immediately preceding fresh cases and their wording and value inventories.
sha256sum "$parent/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt \
    "$parent"/{fresh,regress,historical}/reference.json "$parent"/{fresh,regress,historical}/scripts/*.json \
    > novelty/parent-corpus-and-scripts.sha256
{
    cat "$parent/novelty/archived-utterances.txt"
    for script in "$parent"/{fresh,regress,historical}/scripts/*.json; do jq -er '.turns[].user' "$script"; done
    cat "$parent/novelty"/{values,instructions,held-second-turns}.txt
} > novelty/archived-utterances.txt
jq -r '.values[][]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/values.txt
jq -r '(.wordings[] | .common, .endings[]), (.exclusions | .common, .wordings[].instruction)' \
    "$recipe/design.json" | LC_ALL=C sort -u > novelty/instructions.txt
jq -r '.[].turns[1]' {fresh,abstain}/reference.json | LC_ALL=C sort -u > novelty/held-second-turns.txt
test "$(wc -l < novelty/values.txt)" -eq 16
test "$(wc -l < novelty/instructions.txt)" -eq 17
test "$(wc -l < novelty/held-second-turns.txt)" -eq 160
archive_pass=true
for kind in values instructions held-second-turns; do
    code=0
    rg --color=never --line-number -iF -f "novelty/$kind.txt" novelty/archived-utterances.txt \
        > "novelty/$kind.archive-hits.txt" || code=$?
    if [[ "$code" == 0 ]]; then archive_pass=false; elif [[ "$code" != 1 ]]; then exit "$code"; fi
done
wc -l novelty/{archived-utterances,values,instructions,held-second-turns}.txt novelty/*.archive-hits.txt \
    > novelty/archive-census.txt
for kind in values instructions; do
    jq -Rs --arg cohort "$kind" 'split("\n")|map(select(length>0) | {id:.,cohort:$cohort,turns:[.,.]})' \
        "novelty/$kind.txt" > "novelty/$kind.input.json"
done
jq -s 'add' {fresh,abstain}/reference.json novelty/*.input.json > novelty/train-scan.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" novelty/train-scan.input.json > novelty/train-scan.json
od -An -t u8 -j 8 -N 8 "${fixed[3]}" > novelty/training-token-count.txt
jq -e '.new_full_utterances_per_row_first_then_second as $n |
    $n.fresh[1]==128 and $n.abstain[1]==32 and $n.values==[16,16] and $n.instructions==[17,17]' \
    novelty/train-scan.json > novelty/train.check
test "$archive_pass" = true
