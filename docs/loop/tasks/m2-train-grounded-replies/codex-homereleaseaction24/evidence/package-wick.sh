#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?completed run root}")
archive=$(realpath -m "${2:?new archive directory}")
cd "$r"
test -s raw/end.utc && test "$(cat published/issued.txt)" = 592
(cd published && sha256sum --strict --quiet -c measured.sha256)
(cd evidence && sha256sum --strict --quiet -c dispatch.sha256)
(cd raw && sha256sum --strict --quiet -c streams.sha256)
mkdir "$archive" portable
mapfile -t fixed < <(sed 's/.*  //' panel/frozen/fixed.sha256)
prior=$(dirname "$r")/20261124-codex-homeentryretry-independent/build/target/release/uor-chat
cp --reflink=auto "${fixed[1]}" portable/model.d11
cp --reflink=auto "${fixed[2]}" portable/tokenizer.json
cp "$prior" portable/predecessor-chat
(cd portable && sha256sum model.d11 tokenizer.json predecessor-chat > inputs.sha256)
cmp <(cut -d' ' -f1 portable/inputs.sha256) <(sed -n '2,3p' panel/frozen/fixed.sha256|cut -d' ' -f1; echo 348f1fe15b02644524a8905fbf7a86ab3f2df75a23caf06307854d3e5fd15d51)
{
  find raw grades evidence preflight published review connector smoke portable -type f -print0
  find runtime-dev -maxdepth 2 -type f -name '*.log' -print0
  find panel -type d -name build -prune -o -type f -print0
  printf '%s\0' panel/frozen/build/{Cargo.toml,Cargo.lock,main.rs,target/release/post-home-ordinary-capture}
  printf '%s\0' build/target/release/uor-chat build/*.log build/BINARY.sha256
  cut -d' ' -f3- evidence/source.sha256 | while IFS= read -r f; do printf 'build/source/%s\0' "$f"; done
} | LC_ALL=C sort -uz > "$archive/files.nul"
xargs -0 -a "$archive/files.nul" sha256sum > "$archive/files.sha256"
tar --null --files-from="$archive/files.nul" -cf - | zstd -q -T2 -3 -o "$archive/evidence.tar.zst"
cd "$archive"; sha256sum files.nul files.sha256 evidence.tar.zst > archive.sha256
sha256sum --strict --quiet -c archive.sha256
mkdir restored
zstd -dqc evidence.tar.zst | tar -C restored -xf -
cd restored; sha256sum --strict --quiet -c ../files.sha256
(cd panel/frozen && sha256sum --strict --quiet -c freeze.sha256)
base=(--discrete portable/model.d11 --tokenizer portable/tokenizer.json --protocol 2 --max-tokens 48
      --question-reader-pair-agreement --question-reader-role --question-reader-cursor
      --question-reader-home-entry --question-reader-keep-opening)
pair=$(jq -r '.[0].pair' panel/frozen/fresh/reference.json)
for arm in native wording correct swapped; do
    for group in fresh regress historical; do
        jq -en --argjson test false --slurpfile reference "panel/frozen/$group/reference.json" \
           --slurpfile raw "raw/$group-$arm/rows.jsonl" --slurpfile codec portable/tokenizer.json \
           -f panel/frozen/recipe/grade.jq | cmp - "grades/$group-$arm/rows.json"
    done
    while read -r id member; do
        flags=()
        case "$arm" in
            wording) flags=(--question-reader-home-action wording);;
            correct|swapped)
                choice=repeat
                if [[ "$arm" == correct && "$member" == stop || "$arm" == swapped && "$member" == continue ]]; then choice=stop; fi
                flags=(--question-reader-home-action "$choice");;
        esac
        build/target/release/uor-chat "${base[@]}" "${flags[@]}" --question-reader-trace \
            --script "panel/frozen/fresh/scripts/$id.json" | cmp - "raw/fresh-$arm/trace/$id.json"
    done < <(jq -r --arg pair "$pair" '.[]|select(.pair==$pair)|[.id,.completion]|@tsv' panel/frozen/fresh/reference.json)
done
cd ..
printf 'Verified %s extracted files, 12 full grades and both restored reply traces for one stop/repeat pair in all four arms.\n' "$(wc -l < files.sha256)" > restore.check
sha256sum archive.sha256 evidence.tar.zst > archive-identity.sha256
cat restore.check
