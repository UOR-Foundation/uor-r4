#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?finished run root}")
archive=$(realpath -m "${2:?new archive directory}")
cd "$r"
arms=(baseline entry opener both wrong_entry wrong_opener)
expected=1248
if [[ ${3:-} == independent ]]; then
    arms+=(conditional_opener conditional_both)
    expected=896
fi
test -s raw/end.utc && test "$(cat measured/verified-records.txt)" = "$expected"
(cd evidence && sha256sum --strict --quiet -c FIT.sha256)
(cd raw && sha256sum --strict --quiet -c streams.sha256)
(cd measured && sha256sum --strict --quiet -c measured.sha256)
for group in fresh regress; do
    for arm in "${arms[@]}"; do
        (cd "grades/$group-$arm" && sha256sum --strict --quiet -c grade.sha256)
    done
done
mkdir "$archive" portable
mapfile -t fixed < <(sed 's/.*  //' panel/frozen/fixed.sha256)
cp --reflink=auto "${fixed[1]}" portable/model.d11
cp --reflink=auto "${fixed[2]}" portable/tokenizer.json
old=$(dirname "$r")/20261124-codex-rolecursor/build/target/release/uor-chat
cp "$old" portable/previous-chat
(cd portable && sha256sum model.d11 tokenizer.json previous-chat > inputs.sha256)
cmp <(cut -d' ' -f1 portable/inputs.sha256) <(sed -n '2,3p' panel/frozen/fixed.sha256 |cut -d' ' -f1; echo 8be721e21bcf5b1bc353d26c8d9394d0937d675093c929a1036846673eeff60e)
if [[ ${3:-} == independent ]]; then
    cp "$(dirname "$r")/20261124-codex-homeentryretry/build/target/release/uor-chat" portable/conditional-chat
    echo 'fcabfefe8e5d849f8103092ea79a6e8e2a24217afb6b8b20309d493dc3522b04  portable/conditional-chat' |sha256sum --strict --quiet -c -
fi
{
    find raw grades preflight evidence measured published review smoke portable -type f -print0
    find panel/frozen panel/anchor-fresh panel/anchor-regress panel/anchor-fresh-grade panel/anchor-regress-grade \
        -type d -name build -prune -o -type f -print0
    find panel -mindepth 1 -maxdepth 1 -type f -print0
    find runtime-dev -maxdepth 1 -type f -print0
    printf '%s\0' build/target/release/uor-chat build/*.log build/BINARY.sha256 build/final.utc
    cut -d' ' -f3- evidence/source.sha256 | while IFS= read -r file; do printf 'build/source/%s\0' "$file"; done
} | LC_ALL=C sort -uz > "$archive/files.nul"
xargs -0 -a "$archive/files.nul" sha256sum > "$archive/files.sha256"
tar --null --files-from="$archive/files.nul" -cf - | zstd -q -T2 -3 -o "$archive/evidence.tar.zst"
cd "$archive"; sha256sum files.sha256 files.nul evidence.tar.zst > archive.sha256
sha256sum --strict --quiet -c archive.sha256
mkdir restore-check
zstd -dqc evidence.tar.zst | tar -C restore-check -xf -
cd restore-check
sha256sum --strict --quiet -c ../files.sha256
base=(--discrete portable/model.d11 --tokenizer portable/tokenizer.json --max-tokens 48 --protocol 2
      --question-reader-pair-agreement --question-reader-role --question-reader-cursor)
sample=$(jq -r '.[0].id' panel/frozen/fresh/reference.json)
for arm in "${arms[@]}"; do
    for group in fresh regress; do
        jq -en --argjson test false --slurpfile reference "panel/frozen/$group/reference.json" \
           --slurpfile raw "raw/$group-$arm/rows.jsonl" --slurpfile codec portable/tokenizer.json \
           -f panel/frozen/recipe/grade.jq | cmp - "grades/$group-$arm/rows.json"
    done
    mapfile -t options < <(tail -n +5 "raw/fresh-$arm/ablation.txt")
    client=build/target/release/uor-chat
    if [[ $arm == conditional_* ]]; then client=portable/conditional-chat; fi
    "$client" "${base[@]}" "${options[@]}" --question-reader-trace \
      --script "panel/frozen/fresh/scripts/$sample.json" | cmp - "raw/fresh-$arm/trace/$sample.json"
done
cd ..
date -u +%FT%T.%NZ > verified.utc
printf 'Verified %s archived files, %s grades and a restored real client trace in each of %s arms.\n' "$(wc -l < files.sha256)" "$((2 * ${#arms[@]}))" "${#arms[@]}" > restore.check
sha256sum archive.sha256 restore.check
