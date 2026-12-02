#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath -m "${1:?new frozen panel on Wick}")
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261124-codex-hometransfer"
archive="$runs/20261124-codex-hometransfer-archive/restored"
old="$prior/ordinary/panel"
mkdir "$panel"
cd "$panel"
test "$(findmnt -n -o FSTYPE --target .)" = zfs
mkdir build novelty
cp "$old/fixed.sha256" .
sha256sum --strict --quiet -c fixed.sha256
mapfile -t fixed < <(sed 's/.*  //' fixed.sha256)
cp "$prior/capture"/{Cargo.toml,Cargo.lock} build/
cp "$recipe/targets.rs" build/main.rs
(cd build && "$HOME/.cargo/bin/cargo" build --quiet --release --locked --offline)
build/target/release/post-home-ordinary-capture "${fixed[2]}" "$recipe/design.json" .

cp -a "$old/regress" .
diff -r "$old/regress/scripts" regress/scripts
cmp "$old/regress/reference.json" regress/reference.json
test "$(sha256sum regress/reference.json | cut -d' ' -f1)" = e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce
jq -e 'length==16 and (map(select(.cohort=="prior"))|length)==4
    and (map(select(.cohort=="current"))|length)==12 and all(.[];.expected[-1]==1)' regress/reference.json >/dev/null
for setname in roles long; do
    jq -e --arg set "$setname" '
      length==(if $set=="roles" then 128 else 64 end)
      and length==(map(.id)|unique|length) and length==(map(.turns[1])|unique|length)
      and all(.[]; .expected[-1]==1 and (.expected | map(select(.==1)) | length)==1
          and (.expected|length)<=48)
      and (group_by(.pair)|all(.[];length==2 and (map(.expected)|unique|length)==2
          and (map(.role)|sort)==(if $set=="roles" then ["home","job"] else ["home","stop"] end)))' \
      "$setname/reference.json" >/dev/null
done

sha256sum --strict --quiet -c "$prior/capture/prior-manifests.sha256"
cp "$prior/capture/prior-manifests.sha256" novelty/archived-predecessor-manifests.sha256
find "$prior/capture/primary/scripts" "$prior/capture/replay-stock/scripts" \
    "$old"/{roles,long,regress}/scripts \
    "$archive/capture/primary/scripts" "$archive/capture/replay-stock/scripts" \
    "$archive/ordinary/panel"/{roles,long,regress}/scripts \
    -maxdepth 1 -type f -name '*.json' -print | LC_ALL=C sort > novelty/added-4252-files.txt
test "$(wc -l < novelty/added-4252-files.txt)" -eq 544
xargs -r -d '\n' sha256sum < novelty/added-4252-files.txt > novelty/added-4252.sha256
{
    cat "$prior/capture/prior-turns.txt"
    while IFS= read -r script; do
        jq -er '.turns[].user' "$script"
    done < novelty/added-4252-files.txt
} > novelty/archived-utterances.txt
sha256sum novelty/archived-utterances.txt "$prior/capture/prior-turns.txt" > novelty/archive-inputs.sha256
jq -r '[.roles.values[], .long.values[]][][]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/values.txt
jq -r '.roles.wordings[].questions[]' "$recipe/design.json" | LC_ALL=C sort -u > novelty/role-questions.txt
jq -r '.long.wordings[] | .common, .stop, .home' "$recipe/design.json" | LC_ALL=C sort -u > novelty/long-instructions.txt
jq -r '.[].turns[1]' roles/reference.json long/reference.json | LC_ALL=C sort -u > novelty/held-second-turns.txt
test "$(wc -l < novelty/held-second-turns.txt)" -eq 192
test "$(wc -l < novelty/values.txt)" -eq 24
for field in values role-questions long-instructions held-second-turns; do
    code=0
    rg --color=never --line-number -iF -f "novelty/$field.txt" novelty/archived-utterances.txt \
        > "novelty/$field.archive-hits.txt" || code=$?
    test "$code" -eq 1
done
{
    wc -l novelty/archived-predecessor-manifests.sha256 novelty/added-4252-files.txt \
        novelty/archived-utterances.txt novelty/{values,role-questions,long-instructions,held-second-turns}.txt
    wc -l novelty/*.archive-hits.txt
} > novelty/archive-census.txt
jq -Rs 'split("\n")|map(select(length>0) | {id:.,cohort:"value",turns:[.,.]})' \
    novelty/values.txt > novelty/values.input.json
jq -Rs 'split("\n")|map(select(length>0) | {id:.,cohort:"role_question",turns:[.,.]})' \
    novelty/role-questions.txt > novelty/role-questions.input.json
jq -Rs 'split("\n")|map(select(length>0) | {id:.,cohort:"long_instruction",turns:[.,.]})' \
    novelty/long-instructions.txt > novelty/long-instructions.input.json
jq -s 'add' roles/reference.json long/reference.json novelty/*.input.json > novelty/train-scan.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" novelty/train-scan.input.json > novelty/train-scan.json
jq -e '.new_full_utterances_per_row_first_then_second as $n |
    $n.roles[1]==128 and $n.long[1]==64 and $n.value==[24,24]
    and $n.role_question==[8,8] and $n.long_instruction==[12,12]' novelty/train-scan.json >/dev/null
od -An -t u8 -j 8 -N 8 "${fixed[3]}" > novelty/training-token-count.txt

jq -en --argjson test true --argjson reference '[]' --argjson baseline '[]' --argjson role '[]' \
    --argjson cursor '[]' --argjson combined '[]' -f "$recipe/grade.jq" > grader-controls.json
date -u +%FT%T.%NZ > freeze.utc
sha256sum "$recipe"/{design.json,targets.rs,grade.jq,summarize.jq,registration.md,prepare-wick.sh,run-wick.sh,grade-wick.sh} \
    build/{Cargo.toml,Cargo.lock,main.rs} build/target/release/post-home-ordinary-capture \
    {roles,long,regress}/reference.json {roles,long,regress}/scripts/*.json \
    fixed.sha256 novelty/* grader-controls.json freeze.utc > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
