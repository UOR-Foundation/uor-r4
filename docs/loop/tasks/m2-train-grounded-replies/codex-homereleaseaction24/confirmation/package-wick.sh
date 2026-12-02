#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?completed confirmation}")
first=$(realpath "${2:?original study}")
archive=$(realpath -m "${3:?new archive directory}")
cd "$r"
test -s raw/end.utc && test "$(cat published/scored-issued.txt)" = 740
(cd published && sha256sum --strict --quiet -c measured.sha256)
(cd evidence && sha256sum --strict --quiet -c dispatch.sha256)
(cd raw && sha256sum --strict --quiet -c streams.sha256)
(cd grades && sha256sum --strict --quiet -c candidate.sha256)
mkdir "$archive"
mkdir -p "$archive/extra/portable"
port="$archive/extra/portable"
cp --reflink=auto "$first"/portable/{model.d11,tokenizer.json,predecessor-chat} "$port/"
cp --reflink=auto "$first/build/target/release/uor-chat" "$port/previous-wording"
(cd "$port" && sha256sum --strict --quiet -c "$first/portable/inputs.sha256" &&
 echo 'c03916be53a807ffdf580668570ccfbbe6686d7a9378dad526673dc276533612  previous-wording' | sha256sum --strict --quiet -c -)
{
  find raw grades evidence preflight published review connector smoke scope-controls ownership-controls followup-controls -type f -print0
  find panel -path '*/build' -prune -o -type f -print0
  printf '%s\0' panel/frozen/build/{Cargo.toml,Cargo.lock,main.rs,target/release/post-home-ordinary-capture}
  printf '%s\0' build/target/release/uor-chat build/*.log build/BINARY.sha256
  cut -d' ' -f3- evidence/source.sha256 | while IFS= read -r f; do printf 'build/source/%s\0' "$f"; done
} | LC_ALL=C sort -uz > "$archive/runs.nul"
xargs -0 -a "$archive/runs.nul" sha256sum > "$archive/files.sha256"
(cd "$archive/extra" && sha256sum portable/*) >> "$archive/files.sha256"
tar --null --files-from="$archive/runs.nul" -C "$archive/extra" portable -cf - | zstd -q -T2 -3 -o "$archive/evidence.tar.zst"
cd "$archive"
sha256sum runs.nul files.sha256 evidence.tar.zst > archive.sha256
sha256sum --strict --quiet -c archive.sha256
mkdir restored
zstd -dqc evidence.tar.zst | tar -C restored -xf -
cd restored
sha256sum --strict --quiet -c ../files.sha256
(cd panel/frozen && sha256sum --strict --quiet -c freeze.sha256)
base=(--discrete portable/model.d11 --tokenizer portable/tokenizer.json --protocol 2 --max-tokens 48
  --question-reader-pair-agreement --question-reader-role --question-reader-cursor
  --question-reader-home-entry --question-reader-keep-opening)
ref=panel/frozen/fresh/reference.json
pair=$(jq -r '.[0].pair' "$ref")
for arm in native previous wording correct swapped; do
    for group in fresh regress historical; do
        jq -en --argjson test false --slurpfile reference "panel/frozen/$group/reference.json" \
           --slurpfile raw "raw/$group-$arm/rows.jsonl" --slurpfile codec portable/tokenizer.json \
           -f panel/frozen/recipe/grade.jq | cmp - "grades/$group-$arm/rows.json"
    done
    while read -r id member; do
        exe=build/target/release/uor-chat; extra=()
        case "$arm" in
            previous) exe=portable/previous-wording; extra=(--question-reader-home-action wording);;
            wording) extra=(--question-reader-home-action wording);;
            correct|swapped)
                choice=repeat
                if [[ "$arm" == correct && "$member" == stop || "$arm" == swapped && "$member" == continue ]]; then choice=stop; fi
                extra=(--question-reader-home-action "$choice");;
        esac
        "$exe" "${base[@]}" "${extra[@]}" --question-reader-trace --script "panel/frozen/fresh/scripts/$id.json" | cmp - "raw/fresh-$arm/trace/$id.json"
    done < <(jq -r --arg pair "$pair" '.[]|select(.pair==$pair)|[.id,.completion]|@tsv' "$ref")
done
id=$(head -1 panel/frozen/abstain/runtime-ids.txt)
for arm in native previous wording; do
    jq -en --argjson emit_summary false --slurpfile reference panel/frozen/abstain/reference.json \
        --slurpfile raw "raw/abstain-$arm/rows.jsonl" --slurpfile baseline raw/abstain-native/rows.jsonl \
        -f panel/frozen/recipe/abstain.jq | cmp - "grades/abstain-$arm/rows.json"
    jq -en --argjson emit_summary true --argjson reference '[]' --argjson baseline '[]' \
        --slurpfile raw "grades/abstain-$arm/rows.json" -f panel/frozen/recipe/abstain.jq | cmp - "grades/abstain-$arm/summary.json"
    exe=build/target/release/uor-chat; extra=()
    if [[ "$arm" == previous ]]; then exe=portable/previous-wording; fi
    if [[ "$arm" != native ]]; then extra=(--question-reader-home-action wording); fi
    "$exe" "${base[@]}" "${extra[@]}" --question-reader-trace --script "panel/frozen/abstain/scripts/$id.json" | cmp - "raw/abstain-$arm/trace/$id.json"
done
cd ..
printf 'Verified %s extracted files, all 15 normal and 3 abstention grades, 10 restored stop/repeat traces and 3 restored exclusion traces.\n' "$(wc -l < files.sha256)" > restore.check
sha256sum archive.sha256 evidence.tar.zst > archive-identity.sha256
cat restore.check
