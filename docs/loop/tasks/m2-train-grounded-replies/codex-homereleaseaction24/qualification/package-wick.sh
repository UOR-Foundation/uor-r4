#!/usr/bin/env bash
set -euo pipefail
q=$(realpath "${1:?completed feature verification}")
a=$(realpath -m "${2:?new qualification archive}")
original=$(realpath "${3:?restored confirmation package}")
cd "$q"
(cd parity && sha256sum --strict --quiet -c parity.sha256)
sha256sum --strict --quiet -c build.sha256
(cd probes && sha256sum --strict --quiet -c evidence.sha256)
mkdir "$a"
{
    printf '%s\0' build-wick.sh verify-wick.sh package-wick.sh source.sha256 workspace.git-blobs build.sha256
    find binaries logs probes parity -type f -print0
    cut -d' ' -f3- source.sha256 | while IFS= read -r path; do printf 'build/source/%s\0' "$path"; done
} | LC_ALL=C sort -uz > "$a/files.nul"
xargs -0 -a "$a/files.nul" sha256sum > "$a/files.sha256"
tar --null --files-from="$a/files.nul" -cf - | zstd -T2 -q -3 -o "$a/evidence.tar.zst"
cd "$a"; sha256sum files.nul files.sha256 evidence.tar.zst > archive.sha256
sha256sum --strict --quiet -c archive.sha256
mkdir restored
zstd -dqc evidence.tar.zst | tar -C restored -xf -
(cd restored && sha256sum --strict --quiet -c ../files.sha256)
base=(--discrete "$original/portable/model.d11" --tokenizer "$original/portable/tokenizer.json"
      --protocol 2 --max-tokens 48 --question-reader-pair-agreement --question-reader-role
      --question-reader-cursor --question-reader-home-entry --question-reader-keep-opening)
id=$(head -1 "$original/panel/frozen/fresh/runtime-ids.txt")
for mode in stock development; do
    flags=(); arm=native
    if [[ "$mode" == development ]]; then flags+=(--question-reader-home-action wording); arm=wording; fi
    "restored/binaries/$mode" "${base[@]}" "${flags[@]}" --question-reader-trace --script "$original/panel/frozen/fresh/scripts/$id.json" \
        | cmp - "$original/raw/fresh-$arm/trace/$id.json"
done
printf 'Restored and verified %s files and replayed a native and research trace against the confirmation archive.\n' "$(wc -l < files.sha256)" > restore.check
sha256sum archive.sha256 evidence.tar.zst > archive-identity.sha256
cat restore.check
