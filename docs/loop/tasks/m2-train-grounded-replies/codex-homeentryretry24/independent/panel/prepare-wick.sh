#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new frozen panel on Wick}")
first=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homeentryretry/panel/frozen
mkdir "$panel"
cd "$panel"
test "$(findmnt -n -o FSTYPE --target .)" = zfs
mkdir build novelty
first_freeze=cbb158acd88aa26b3a96a771d7928764e190223faa18d57a7d41f866988ba179
printf '%s  %s\n' "$first_freeze" "$first/freeze.sha256" > novelty/first-study-freeze.sha256
sha256sum --strict --quiet -c novelty/first-study-freeze.sha256
(cd "$first" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
cp "$first/fixed.sha256" .
cp "$first/freeze.sha256" novelty/first-study-input-manifest.sha256
mapfile -t fixed < <(sed 's/.*  //' fixed.sha256)
cp "$first/build"/{Cargo.toml,Cargo.lock} build/
cp "$recipe/targets.rs" build/main.rs
(cd build && "$HOME/.cargo/bin/cargo" build --quiet --release --locked --offline)
build/target/release/post-home-ordinary-capture "${fixed[2]}" "$recipe/design.json" .
jq -ef "$recipe/validate-design.jq" fresh/reference.json > design.check
cp -a "$first/regress" .
diff -r "$first/regress/scripts" regress/scripts
cmp "$first/regress/reference.json" regress/reference.json
test "$(sha256sum regress/reference.json | cut -d' ' -f1)" = e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce
jq -e 'length==16 and all(.[];(.expected[-1]==1) and (.expected|map(select(.==1))|length)==1)' \
    regress/reference.json > regress.check

sha256sum "$first/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt \
    "$first/fresh/reference.json" "$first"/fresh/scripts/*.json > novelty/first-study-corpus-and-scripts.sha256
{
    cat "$first/novelty/archived-utterances.txt"
    for script in "$first"/fresh/scripts/*.json; do jq -er '.turns[].user' "$script"; done
    cat "$first/novelty"/{values,instructions,held-second-turns}.txt
} > novelty/archived-utterances.txt
jq -r '.values[][]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/values.txt
jq -r '.wordings[] | .common, .horizons[][]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/instructions.txt
jq -r '.[].turns[1]' fresh/reference.json | LC_ALL=C sort -u > novelty/held-second-turns.txt
test "$(wc -l < novelty/values.txt)" -eq 8
test "$(wc -l < novelty/instructions.txt)" -eq 14
test "$(wc -l < novelty/held-second-turns.txt)" -eq 96
archive_pass=true
for kind in values instructions held-second-turns; do
    code=0
    rg --color=never --line-number -iF -f "novelty/$kind.txt" novelty/archived-utterances.txt \
        > "novelty/$kind.archive-hits.txt" || code=$?
    if [[ "$code" == 0 ]]; then archive_pass=false; elif [[ "$code" != 1 ]]; then exit "$code"; fi
done
{
    wc -l novelty/first-study-corpus-and-scripts.sha256 novelty/archived-utterances.txt \
        novelty/{values,instructions,held-second-turns}.txt
    wc -l novelty/*.archive-hits.txt
} > novelty/archive-census.txt
for kind in values instructions; do
    jq -Rs --arg cohort "$kind" 'split("\n")|map(select(length>0) | {id:.,cohort:$cohort,turns:[.,.]})' \
        "novelty/$kind.txt" > "novelty/$kind.input.json"
done
jq -s 'add' fresh/reference.json novelty/*.input.json > novelty/train-scan.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" novelty/train-scan.input.json > novelty/train-scan.json
od -An -t u8 -j 8 -N 8 "${fixed[3]}" > novelty/training-token-count.txt
jq -e '.new_full_utterances_per_row_first_then_second as $n |
    $n.fresh[1]==96 and $n.values==[8,8] and $n.instructions==[14,14]' novelty/train-scan.json >/dev/null
test "$archive_pass" = true
