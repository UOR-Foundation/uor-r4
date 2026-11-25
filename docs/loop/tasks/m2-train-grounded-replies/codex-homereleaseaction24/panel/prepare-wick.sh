#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new frozen panel on Wick}")
runs=/mnt/plexpool/uor-r4-corpus/runs
first_run="$runs/20261124-codex-homeentryretry"
prior_run="$first_run-independent"
first="$first_run/panel/frozen"
prior="$prior_run/panel/frozen"
archive="$prior_run-archive"
mkdir "$panel"
cd "$panel"
test "$(findmnt -n -o FSTYPE --target .)" = zfs
mkdir build novelty provenance
printf '%s  %s\n' \
    cbb158acd88aa26b3a96a771d7928764e190223faa18d57a7d41f866988ba179 "$first/freeze.sha256" \
    bf57a8f29d55b66807378a46566653f107c991b000bf1125df3a34bb37bbba66 "$prior/freeze.sha256" \
    dd032b847176a2a98c1b5d62a5bd5fd2b72aff4a62710c8a5b44bf6425766a16 "$archive/archive.sha256" \
    > provenance/parents.sha256
sha256sum --strict --quiet -c provenance/parents.sha256
for old in "$first" "$prior"; do
    (cd "$old" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
done
(cd "$archive" && sha256sum --strict --quiet -c archive.sha256)
cp "$prior/fixed.sha256" .
cmp fixed.sha256 "$first/fixed.sha256"
mapfile -t fixed < <(sed 's/.*  //' fixed.sha256)
cp "$prior_run/build/BINARY.sha256" anchor-executable.sha256
cmp anchor-executable.sha256 "$archive/restore-check/build/BINARY.sha256"
sha256sum --strict --quiet -c anchor-executable.sha256
anchor_name=build/target/release/uor-chat
cmp "$prior_run/$anchor_name" "$archive/restore-check/$anchor_name"
sha256sum "$archive/restore-check/$anchor_name" > provenance/archived-anchor.sha256
sha256sum "$first_run/grades/fresh-both/rows.json" \
    "$first_run/grades/fresh-both/grade.sha256" > provenance/historical-grade.sha256
(cd "$first_run/grades/fresh-both" && sha256sum --strict --quiet -c grade.sha256)

cp "$prior/build"/{Cargo.toml,Cargo.lock} build/
cp "$recipe/targets.rs" build/main.rs
(cd build && CARGO_BUILD_JOBS=4 "$HOME/.cargo/bin/cargo" build --quiet --release --locked --offline)
build/target/release/post-home-ordinary-capture "${fixed[2]}" "$recipe/design.json" .
jq -ef "$recipe/validate-design.jq" fresh/reference.json > design.check
cp -a "$prior/regress" .
diff -r "$first/regress" regress
test "$(sha256sum regress/reference.json | cut -d' ' -f1)" = e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce
jq -e 'length==16 and all(.[];(.expected[-1]==1) and (.expected|map(select(.==1))|length)==1)' \
    regress/reference.json > regress.check

mkdir -p historical/scripts
jq -e 'map(select(.fact==3 and .order==0 and .horizon==2 and .completion=="stop"))
    | if length==4 and all(.[];.units[0].value=="lime kiln operator" and .units[1].value=="lime ridge village")
      then . else error("historical row selection mismatch") end' "$first/fresh/reference.json" \
    > historical/reference.json
jq -e --slurpfile ref historical/reference.json '
    ($ref[0]|map(.id)|sort) as $ids |
    map(select(.id as $id | $ids|index($id))) |
    length==4 and all(.[];.grade.first.exact and .grade.retry and (.grade.returned.exact|not))' \
    "$first_run/grades/fresh-both/rows.json" > historical.check
while IFS= read -r id; do
    cp "$first/fresh/scripts/$id.json" "historical/scripts/$id.json"
    cmp "$first/fresh/scripts/$id.json" "historical/scripts/$id.json"
done < <(jq -r '.[].id' historical/reference.json)
sha256sum "$first/fresh/reference.json" > provenance/historical-inputs.sha256
while IFS= read -r id; do
    sha256sum "$first/fresh/scripts/$id.json" >> provenance/historical-inputs.sha256
done < <(jq -r '.[].id' historical/reference.json)

# The independent archive census already contains the first study's inputs and new phrases.
# Add its own frozen fresh, regression and phrase inventories to cover both parents.
sha256sum "$prior/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt \
    "$prior"/{fresh,regress}/reference.json "$prior"/{fresh,regress}/scripts/*.json \
    "$first"/fresh/reference.json "$first"/fresh/scripts/*.json > novelty/parent-corpus-and-scripts.sha256
{
    cat "$prior/novelty/archived-utterances.txt"
    for script in "$prior"/{fresh,regress}/scripts/*.json; do jq -er '.turns[].user' "$script"; done
    cat "$prior/novelty"/{values,instructions,held-second-turns}.txt
} > novelty/archived-utterances.txt
jq -r '.values[][]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/values.txt
jq -r '.wordings[] | .common, .endings[]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/instructions.txt
jq -r '.[].turns[1]' fresh/reference.json | LC_ALL=C sort -u > novelty/held-second-turns.txt
test "$(wc -l < novelty/values.txt)" -eq 16
test "$(wc -l < novelty/instructions.txt)" -eq 12
test "$(wc -l < novelty/held-second-turns.txt)" -eq 128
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
jq -s 'add' fresh/reference.json novelty/*.input.json > novelty/train-scan.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" novelty/train-scan.input.json > novelty/train-scan.json
od -An -t u8 -j 8 -N 8 "${fixed[3]}" > novelty/training-token-count.txt
jq -e '.new_full_utterances_per_row_first_then_second as $n |
    $n.fresh[1]==128 and $n.values==[16,16] and $n.instructions==[12,12]' novelty/train-scan.json > novelty/train.check
test "$archive_pass" = true
