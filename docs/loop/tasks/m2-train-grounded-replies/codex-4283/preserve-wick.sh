#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
base=/mnt/plexpool/uor-r4-corpus/runs
r="$base/20261125-codex-governing-source-pairs"
q="$base/20261125-codex-within-prompt-scope-margin"
b="$base/20261125-codex-bound-instruction-state"
old="$q/repo-methods-v1/docs/loop/tasks/m2-train-grounded-replies/codex-4281"
parent="$b/custody-v1/signed/parent.d11"
sha() { sha256sum "$1" | cut -d' ' -f1; }
case ${1:?pack, publish, replay or archive} in
pack)
    bash "$old/preserve-wick.sh" pack "$r/models" "$parent" "${2:?compact measured evidence}" \
        "${3:?fresh packet directory}"
    ;;
publish)
    inbox=$(realpath "${2:?sealed upload folder}")
    dst=$(realpath -m "${3:?fresh download directory}")
    (cd "$inbox" && sha256sum --strict --quiet -c SHA256SUMS)
    hf="$HOME/.local/bin/hf"
    repo=caseyallard/uor-r4-store
    archive=$(sha "$inbox/measurement.tar.zst")
    key="results/codex/governing-source-pairs-20261125-${archive:0:12}"
    mkdir "$dst"
    "$hf" datasets info "$repo" --json | jq -e 'select(.private==true)|{private}' > "$dst/privacy.json"
    "$hf" upload "$repo" "$inbox" "$key" --repo-type dataset \
        --commit-message '[codex] Preserve the source-training comparison and D11 prefixes' --format json > "$dst/upload.json"
    rev=$("$hf" datasets info "$repo" --json | jq -er 'select(.private)|.sha')
    [[ $rev =~ ^[0-9a-f]{40}$ ]]
    "$hf" download "$repo" --repo-type dataset --revision "$rev" --include "$key/*" \
        --local-dir "$dst/download" --quiet > "$dst/download.log"
    for name in MEMBERS.sha256 SHA256SUMS measurement.tar.zst; do cmp "$inbox/$name" "$dst/download/$key/$name"; done
    bash "$old/preserve-wick.sh" restore "$dst/download/$key" "$parent" "$dst/restored"
    jq -n --arg repo "$repo" --arg path "$key" --arg rev "$rev" --arg archive "$archive" \
        --arg list "$(sha "$dst/restored/restored.tsv")" --argjson bytes "$(du -bc "$inbox/"* | awk 'END{print $1}')" \
        '{repo:$repo,path:$path,revision:$rev,archive_sha256:$archive,upload_bytes:$bytes,
          exact_d11:9,restored_tsv_sha256:$list}' > "$dst/receipt.json"
    ;;
replay)
    bash "$old/preserve-wick.sh" replay "${2:?reconstructed D11 directory}" "$r/held/primary/capture-candidate-v1" \
        "$r/held/primary/panel-v1" "$b/clients/v4/uor-chat" "$b/custody-v1/signed/tokenizer.json" "${3:?fresh replay directory}"
    ;;
archive)
    dst=$(realpath -m "${2:?new ZFS archive sibling}")
    [[ $dst == "$r"-archive* && ! -e $dst ]]
    test "$(findmnt -no FSTYPE --target "$r")" = zfs
    test -s "$r/portable-restore-v1/receipt.json"
    test -s "$r/portable-replay-v1/identical.tsv"
    mkdir "$dst" "$dst/payload"
    # Retain data, methods, logs, sealed negative diagnostics and the executables
    # named in the original receipts. Exclude reproducible intermediate object caches.
    cd "$r"
    find . -type f ! -path '*/target/*' ! -path '*/target-*/*' ! -path '*/.git/*' -print0 > "$dst/files.nul"
    find . -type f \( -path '*/target/release/*' -o -path '*/target-*/release/*' \) ! -path '*/deps/*' ! -path '*/.fingerprint/*' \
        ! -path '*/build/*' ! -path '*/incremental/*' ! -path '*/examples/*' -executable -print0 >> "$dst/files.nul"
    LC_ALL=C sort -zu "$dst/files.nul" -o "$dst/files.nul"
    # Sealed source directories can be read-only. Keep destination directories
    # writable during population while linking the immutable file contents.
    rsync --from0 --files-from="$dst/files.nul" --recursive --link-dest="$r" \
        --chmod=Du+rwx --omit-dir-times "$r/" "$dst/payload/"
    (cd "$dst/payload" && xargs -0 -r sha256sum < "$dst/files.nul") > "$dst/files.sha256"
    sha256sum --quiet --strict -c "$dst/files.sha256"
    (cd "$dst/payload" && sha256sum --quiet --strict -c "$dst/files.sha256")
    jq -n --arg digest "$(sha "$dst/files.sha256")" --argjson n "$(wc -l < "$dst/files.sha256")" \
        --argjson bytes "$(find "$dst/payload" -type f -printf '%s\n' | awk '{n+=$1} END{printf "%.0f",n}')" \
        '{verified_source_and_same_pool_archive:true,files:$n,logical_bytes:$bytes,files_sha256:$digest}' > "$dst/receipt.json"
    ;;
*) exit 64 ;;
esac
