#!/usr/bin/env bash
# Restore the sealed run, regrade every arm, and replay matched conversations.
set -euo pipefail
run=$(realpath "${1:?completed study}")
archive=$(realpath -m "${2:?new archive directory}")
cd "$run"
(cd results && sha256sum --strict --quiet -c results.sha256)
(cd raw && sha256sum --strict --quiet -c streams.sha256)
(cd grades && sha256sum --strict --quiet -c grades.sha256)
(cd audit && sha256sum --strict --quiet -c audit.sha256)
(cd reconciliation && sha256sum --strict --quiet -c agreement.sha256)
(cd published && sha256sum --strict --quiet -c published.sha256)
mkdir "$archive" "$run/portable"
mapfile -t fixed < <(sed 's/.*  //' panel/frozen/fixed.sha256)
cp --reflink=auto "${fixed[1]}" portable/model.d11
cp --reflink=auto "${fixed[2]}" portable/tokenizer.json
cp --reflink=auto "$(sed 's/.*  //' panel/frozen/anchor-executable.sha256)" portable/signed-stock
cp --reflink=auto "$(sed 's/.*  //' panel/frozen/anchor-correct-executable.sha256)" portable/signed-development
(cd portable && sha256sum model.d11 tokenizer.json signed-stock signed-development > portable.sha256)
{
    find raw grades results reconciliation published anchor.ordinary anchor.correct binaries checks logs portable audit audit-source audit-control \
        panel preparation controls-source controls-v1 evidence -type f
    ls build-wick.sh check-build-wick.sh run-wick.sh measure-wick.sh cases.jq counts.jq reconcile.jq contrast.jq reconcile-wick.sh examples.jq publish-wick.sh package-wick.sh source.sha256 workspace.git-blobs build.sha256
} | LC_ALL=C sort -u > "$archive/paths.txt"
xargs -d '\n' sha256sum < "$archive/paths.txt" > "$archive/files.sha256"
tar -cf - -T "$archive/paths.txt" | zstd -q -T2 -3 -o "$archive/evidence.tar.zst"
cd "$archive"
sha256sum evidence.tar.zst files.sha256 paths.txt > archive.sha256
mkdir restored
zstd -dc evidence.tar.zst | tar -C restored -xf -
cd restored && sha256sum --strict --quiet -c ../files.sha256
(cd portable && sha256sum --strict --quiet -c portable.sha256)
for group in fresh regress historical; do
    for arm_path in grades/"$group"/*; do
        arm=${arm_path##*/}
        jq -en --argjson test false --slurpfile reference "panel/frozen/$group/reference.json" \
            --slurpfile raw "raw/$group/$arm/rows.jsonl" --slurpfile codec portable/tokenizer.json \
            -f panel/frozen/recipe/grade.jq | cmp - "$arm_path/rows.json"
    done
done
set_args=(--discrete portable/model.d11 --tokenizer portable/tokenizer.json --protocol 2 --max-tokens 48
          --question-reader-pair-agreement --question-reader-role --question-reader-cursor
          --question-reader-home-entry --question-reader-keep-opening --question-reader-trace)
replays=0
# Select one pre-ordered fact/wording in both declaration orders, both requested actions.
while read -r id action; do
    script="panel/frozen/fresh/scripts/$id.json"
    for binname in stock baseline; do
        if [[ $binname == stock ]]; then
            binary=binaries/stock; extra=()
        else
            binary=binaries/development; extra=(--question-reader-home-action "$action")
        fi
        "$binary" "${set_args[@]}" "${extra[@]}" --script "$script" | cmp - "raw/fresh/$binname/trace/$id.json"
        replays=$((replays+1))
    done
    for anchor in native question declaration; do
        for next in native generated wrong-user; do
            binaries/development "${set_args[@]}" --question-reader-home-action "$action" \
                --question-reader-job-anchor "$anchor" --question-reader-repeat-next "$next" --script "$script" \
                | cmp - "raw/fresh/$anchor-$next/trace/$id.json"
            replays=$((replays+1))
        done
    done
done < <(jq -r '.[0].wording as $style|.[]|select(.fact==0 and .wording==$style)|
           [.id,(if .completion=="continue" then "repeat" else "stop" end)]|@tsv' panel/frozen/fresh/reference.json)
test "$replays" = 44
cd ..
printf 'Verified %s restored files, regraded all 33 streams, and replayed %s two-turn traces.\n' \
    "$(wc -l < files.sha256)" "$replays" > restore.check
sha256sum archive.sha256 evidence.tar.zst > archive-identity.sha256
cat restore.check
