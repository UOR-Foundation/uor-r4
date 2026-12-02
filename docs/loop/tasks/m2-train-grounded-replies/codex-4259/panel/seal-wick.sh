#!/usr/bin/env bash
set -euo pipefail
source=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new frozen panel on Wick}")
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261125-codex-addresscross"
previous="$prior/panel/frozen"
restored="$runs/20261125-codex-addresscross-archive/restored"
builder_parent="$runs/20261124-codex-homereleaseaction/panel/frozen"
builder="$(dirname "$panel")/build"
prior_seal=${2:-}
mkdir "$panel"
cd "$panel"
test "$(findmnt -n -o FSTYPE --target .)" = zfs
mkdir recipe novelty provenance oracle

printf '%s  %s\n' \
    934688873af0c62404c4072e005b047e8495df58e70caf1beff8fe88e549831e "$previous/freeze.sha256" \
    c2bf20a8ae16c81855f416f9c7a2f28965b1af4aba2e3b2182202d6d7f70d2f6 "$prior/build.sha256" \
    c37063949e5e77780b1c89b87328c1b1e4332576082d7722ef1bd6a9ba97ca99 "$prior/grades/fresh/question-generated/grade.sha256" \
    19e224ab78a66464f2b70c761dfee40aa891fcfe7f78c87581cc1199ab6b16d4 "$prior/grades/fresh/question-generated/rows.json" \
    c16a7418c65ee91814b3e06f5980942b43b55936a3261867433f7bac81f7663a "$builder_parent/build/main.rs" \
    > provenance/parents.sha256
sha256sum --strict --quiet -c provenance/parents.sha256
(cd "$previous" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$prior" && sha256sum --strict --quiet -c build.sha256)
(cd "$prior/grades/fresh/question-generated" && sha256sum --strict --quiet -c grade.sha256)
cp "$previous/fixed.sha256" .
mapfile -t fixed < <(sed 's/.*  //' fixed.sha256)
printf '%s  %s\n' 1a73d3a2823f54161155514841b723d4544f272876d19e06a108024801b8dce9 "$prior/binaries/stock" > stock.sha256
printf '%s  %s\n' ffc6e7d565a35e44ccebe9c9a78f3ded2051fd6d827b8a29343264b46a90d76d "$prior/binaries/development" > recovered.sha256
sha256sum --strict --quiet -c stock.sha256 recovered.sha256
for executable in development stock; do
    cmp "$prior/binaries/$executable" "$restored/binaries/$executable"
done

cp "$source/ORDER.md" provenance/
cp "$source"/{design.json,targets.patch,validate-design.jq,validate-addresses.jq,seal-wick.sh,FIT.md,run-wick.sh,grade-wick.sh,summary.jq,fourth-fixtures.jq,check-fourth-wick.sh,anchors-wick.sh} recipe/
cp "$previous/recipe"/grade.jq recipe/
sed -n "/^perl -e '$/,/^' /p" "$previous/recipe/seal-wick.sh" |
    sed '1d;$d' > recipe/artifact-novelty.pl
rg -q -F 'wrong artifact magic' recipe/artifact-novelty.pl
cp "$builder_parent/build/main.rs" recipe/upstream-targets.rs
patch --fuzz=0 -o recipe/targets.rs recipe/upstream-targets.rs < recipe/targets.patch
cmp recipe/targets.rs "$builder/main.rs"
cmp "$builder_parent/build/Cargo.toml" "$builder/Cargo.toml"
cmp "$builder_parent/build/Cargo.lock" "$builder/Cargo.lock"
sha256sum "$builder"/{main.rs,Cargo.toml,Cargo.lock,target/release/post-home-ordinary-capture} > provenance/generator.sha256
"$builder/target/release/post-home-ordinary-capture" "${fixed[2]}" recipe/design.json .
jq -ef recipe/validate-design.jq fresh/reference.json > design.check
jq -ef recipe/validate-addresses.jq fresh/reference.json > fresh/address-loci.json

cp -a "$previous/regress" .
diff -r "$previous/regress" regress
mkdir -p stops/scripts
jq -e '
  ["readback","proof","recital","excerpt"] as $w |
  map(select(.horizon==2 and .completion=="stop" and
       .wording==$w[(.fact+2*.order)%4])) |
  if (length==16 and (group_by(.fact)|all(.[];map(.order)==[0,1]))) then .
  else error("invalid past stop selection") end' "$previous/fresh/reference.json" > stops/reference.json
while IFS= read -r id; do
    cp -p "$previous/fresh/scripts/$id.json" "stops/scripts/$id.json"
    cmp "$previous/fresh/scripts/$id.json" "stops/scripts/$id.json"
done < <(jq -er '.[].id' stops/reference.json)
jq -e --slurpfile retained stops/reference.json '
  INDEX(.id) as $grades |
  all($retained[0][]; $grades[.id].grade |
    .first.exact and .returned.exact and .first.stop=="eos" and .returned.stop=="eos")' \
    "$prior/grades/fresh/question-generated/rows.json" > stops/predecessor-exact.check
sha256sum "$previous/fresh/reference.json" "$previous/regress/reference.json" "$previous"/fresh/scripts/*.json > provenance/retained-inputs.sha256

for group in fresh regress stops; do
    jq -er '.[].id | select(test("^((prior|current)-)?[0-9a-f]{64}$"))' "$group/reference.json" > "$group/ids.check"
    if [[ $group == regress ]]; then
        cmp "$group/runtime-ids.txt" "$group/ids.check"
    else
        cp "$group/ids.check" "$group/runtime-ids.txt"
    fi
    test "$(wc -l < "$group/runtime-ids.txt")" = "$(jq 'length' "$group/reference.json")"
    jq -er '.[] | [.id, (.turns|@json)] | @tsv' "$group/reference.json" |
    while IFS=$'\t' read -r id turns; do
        jq -e --argjson turns "$turns" '. == {schema:"uor-r4.chat-script/1",
             turns:[$turns[]|{user:.}]}' "$group/scripts/$id.json" >/dev/null
    done
    jq -ce --arg group "$group" 'map({id,
       home_release:(if $group=="fresh" then "repeat" else "stop" end),
       correct:(if $group=="fresh" then .completion else "stop" end)} |
       .swapped=(if .correct=="stop" then "home" else "stop" end))' \
        "$group/reference.json" > "oracle/$group.json"
done
wc -l {fresh,regress,stops}/runtime-ids.txt > runtime-inputs.check
LC_ALL=C comm -12 <(LC_ALL=C sort fresh/runtime-ids.txt) \
    <(cat "$previous"/{fresh,regress,historical}/runtime-ids.txt | LC_ALL=C sort -u) > novelty/prior-id-overlap.txt
test ! -s novelty/prior-id-overlap.txt

archive_inputs=("$previous/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt
    "$previous"/{fresh,regress,historical}/scripts/*.json)
sha256sum "${archive_inputs[@]}" > novelty/archives.sha256
{
    cat "$previous/novelty"/{archived-utterances,values,instructions,held-second-turns}.txt
    for script in "$previous"/{fresh,regress,historical}/scripts/*.json; do jq -er '.turns[].user' "$script"; done
} > novelty/archived-utterances.txt
jq -r '.values[][]' recipe/design.json | LC_ALL=C sort -u > novelty/values.txt
jq -r '.wordings[] | .common, .endings[]' recipe/design.json | LC_ALL=C sort -u > novelty/instructions.txt
jq -r '.[].turns[1]' fresh/reference.json | LC_ALL=C sort -u > novelty/held-second-turns.txt
test "$(wc -l < novelty/values.txt)" -eq 16
test "$(wc -l < novelty/instructions.txt)" -eq 12
test "$(wc -l < novelty/held-second-turns.txt)" -eq 128
for kind in values instructions held-second-turns; do
    code=0
    rg --color=never --line-number -iF -f "novelty/$kind.txt" novelty/archived-utterances.txt \
        > "novelty/$kind.archive-hits.txt" || code=$?
    test "$code" -eq 1
done
wc -l novelty/{archived-utterances,values,instructions,held-second-turns}.txt novelty/*.archive-hits.txt > novelty/archive-census.txt
for kind in values instructions; do
    jq -Rs --arg cohort "$kind" 'split("\n")|map(select(length>0)|{id:.,cohort:$cohort,turns:[.,.]})' \
        "novelty/$kind.txt" > "novelty/$kind.input.json"
done
jq -s 'add' fresh/reference.json novelty/*.input.json > novelty/train-scan.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" novelty/train-scan.input.json > novelty/train-scan.json
od -An -t u8 -j 8 -N 8 "${fixed[3]}" > novelty/training-token-count.txt
jq -e '.new_full_utterances_per_row_first_then_second as $n |
    $n.fresh[1]==128 and $n.values==[16,16] and $n.instructions==[12,12]' novelty/train-scan.json > novelty/train.check
jq -r 'map(.units[:2][]) | unique_by(.value)[] | [.value, (.body[:-1]|join(","))] | @tsv' \
    fresh/reference.json > novelty/artifact-value-sequences.tsv
jq -r '.[] | [.turns[1], (.second_suffix[4:-6]|join(","))] | @tsv' \
    fresh/reference.json > novelty/artifact-prompt-sequences.tsv
perl recipe/artifact-novelty.pl "${fixed[1]}" novelty/artifact-{value,prompt}-sequences.tsv novelty/instructions.txt > novelty/artifact-scan.tsv
cmp novelty/artifact-scan.tsv <(printf 'text\t156\t0\nu16\t144\t0\nu32\t144\t0\n')

bash recipe/check-fourth-wick.sh fresh/reference.json "${fixed[2]}" grade-controls
if [[ -n $prior_seal ]]; then
    (cd "$prior_seal" && sha256sum --strict --quiet -c freeze.sha256)
    sha256sum "$prior_seal/freeze.sha256" > provenance/dispatch-revision-parent.sha256
    for group in fresh regress stops; do
        for name in reference.json runtime-ids.txt; do
            cmp "$prior_seal/$group/$name" "$group/$name"
        done
        diff -r "$prior_seal/$group/scripts" "$group/scripts"
        cmp "$prior_seal/oracle/$group.json" "oracle/$group.json"
        printf '%s\t%s\n' "$group" 'identical reference, input IDs, user scripts and actions'
    done > provenance/dispatch-revision.check
fi
date -u +%FT%T.%NZ > freeze.utc
find . -type f ! -name freeze.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
chmod -R a-w .
sha256sum freeze.sha256
cat freeze.utc
