#!/usr/bin/env bash
# Preserve closed experiment and restore records, including unsuccessful attempts.
set -euo pipefail
test "$(hostname -s)" = wick
r=$(realpath "${1:?closed run}")
archive=$(realpath -m "${2:?unused sibling ZFS archive}")
source "$r/panel-input/predecessor-paths.sh"
test "$(findmnt -no FSTYPE --target "$r")" = zfs
test -s "$r/portable-restore-v1/receipt.json"
test -s "$r/portable-replay-v1/identical.tsv"
test -s "$r/compact-readout-v1/SHA256SUMS"
test -s "$r/learned-writer-v1/summary.json"
test -s "$r/complement-writer-v1/summary.json"
test -s "$r/link-selections-complement-v1/SHA256SUMS"
test -s "$r/grade-complement-v1/SHA256SUMS"
custody=$(realpath -m "${3:-$r/custody-v1}")
[[ $custody == "$r"/custody-* ]]
mkdir "$custody" "$custody/signed" "$custody/matched"
cp -lL "$stock_model" "$custody/signed/parent.d11"
cp -lL "$codec" "$custody/signed/tokenizer.json"
cp -lL "$joint/input/teacher.jsonl" "$custody/teacher.jsonl"
for fold in {0..8}; do
    cp -lL "$root/relation-models-v1/matched/fold-$fold/ordered-all.d11" "$custody/matched/fold-$fold.d11"
done
(cd "$custody" && sha256sum signed/* matched/* teacher.jsonl > sources.sha256)
cd "$r"
# Full raw/grading roots and binaries, including closed unsuccessful versions.
# The private restore's downloaded cache and repeated full weights can be rebuilt
# from its packet and signed parent. Preserve the verified restore receipts.
{
    find . -mindepth 1 -maxdepth 1 ! -name build ! -name panel-target ! -name portable-restore-v1 -printf '%P\n'
    find portable-restore-v1 -maxdepth 1 -type f
    echo portable-restore-v1/restored/restored.tsv
    find build -maxdepth 1 -type f
    find build -mindepth 1 -maxdepth 1 -type d -name '*source'
    for tree in build/fit-v1 build/fit-inspect-v1 build/fit-inspect-v2; do
        find "$tree" -maxdepth 1 -type f
        echo "$tree/source"
        echo "$tree/target/release/bound-instruction-fit"
    done
    echo build/counterbalance-target/release/bound-instruction-panel
    echo panel-target/release/bound-instruction-panel
    echo build/target/release/bound-writer-readback
    echo build/target/release/uor-chat
} | LC_ALL=C sort -u > "$custody/paths.txt"
while IFS= read -r path; do test -e "$path" || { echo "Missing archive input $path" >&2; exit 1; }; done < "$custody/paths.txt"
bash "$r/build/source/docs/loop/tasks/m2-train-grounded-replies/codex-4276/store-wick.sh" seal "$r" "$custody/paths.txt" "$archive"
(cd "$r" && sha256sum --strict --quiet -c "$archive/files.sha256")
