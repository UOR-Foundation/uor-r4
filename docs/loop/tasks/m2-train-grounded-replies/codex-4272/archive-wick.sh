#!/usr/bin/env bash
# Preserve the raw measurements on ZFS. Publish small model prefixes, fit evidence and results.
set -euo pipefail
test "$(hostname -s)" = wick
mode=${1:?seal, packet, verify or publish}
shift
digest() { sha256sum "$1" | cut -d' ' -f1; }
manifest() { (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum); }
case "$mode" in
seal)
    run=$(realpath "$1"); dst=$(realpath -m "$2"); shift 2
    test "$(findmnt -no FSTYPE --target "$run")" = zfs
    mkdir "$dst" "$dst/payload"
    dest="$dst/payload"
    # Enumerate finished directories. Queued primary jobs write their own later receipt.
    for name in "$@"; do
        [[ $name != /* && $name != *..* ]]
        (cd "$run" && cp -al --parents -- "$name" "$dest")
    done
    mkdir "$dest/input"
    cp -lL "$run/input/"* "$dest/input/"
    if [[ -n $(find "$dest" -type l -print -quit) ]]; then
        echo 'Archive contains an unresolved symbolic link' >&2; exit 1
    fi
    manifest "$dest" > "$dst/files.sha256"
    (cd "$dest" && sha256sum --strict --quiet -c ../files.sha256)
    logical=$(find "$dest" -type f -printf '%s\n' | awk '{n+=$1} END{printf "%.0f",n}')
    jq -n --arg digest "$(digest "$dst/files.sha256")" --argjson files "$(wc -l < "$dst/files.sha256")" --argjson bytes "$logical" \
       '{files:$files,logical_bytes:$bytes,manifest_sha256:$digest,readback:true}' > "$dst/receipt.json"
    ;;
packet)
    archive=$(realpath "$1"); out=$(realpath -m "$2"); shift 2
    data="$archive/payload"; mkdir "$out" "$out/members" "$out/upload"
    dst="$out/members"; mkdir "$dst/prefixes"
    cp "$archive/receipt.json" "$dst/zfs.json"
    for name in "$@"; do
        [[ $name != /* && $name != *..* ]]
        (cd "$data" && cp -r --parents "$name" "$dst")
    done
    model="$data/models-v1"; base="$data/input/parent.d11"
    size=$(stat -c %s "$base")
    digest "$base" > "$dst/prefixes/parent.sha256"
    cp "$model/manifest.json" "$dst/prefixes/models.json"
    for arm in independent joint; do
        for fold in {0..8}; do
            file="$model/$arm/fold-$fold/ordered-all.d11"
            cmp -s "$base" <(tail -c "$size" "$file")
            head -c "$(( $(stat -c %s "$file") - size ))" "$file" > "$dst/prefixes/$arm-$fold.prefix"
        done
    done
    manifest "$dst" > "$out/upload/MEMBERS.sha256"
    tar -C "$dst" --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -cf - . | zstd -q -T2 -15 -o "$out/upload/measured.tar.zst"
    (cd "$out/upload" && sha256sum measured.tar.zst MEMBERS.sha256 > SHA256SUMS)
    ;;
verify)
    upload=$(realpath "$1"); parent=$(realpath "$2"); out=$(realpath -m "$3")
    (cd "$upload" && sha256sum --strict --quiet -c SHA256SUMS)
    mkdir "$out" "$out/members" "$out/models"
    zstd -qd -c "$upload/measured.tar.zst" | tar -xf - -C "$out/members"
    manifest "$out/members" | cmp - "$upload/MEMBERS.sha256"
    prefixes="$out/members/prefixes"
    test "$(digest "$parent")" = "$(cat "$prefixes/parent.sha256")"
    jq -e 'length==18 and ([.[]|[.method,.fold]]|unique|length)==18' "$prefixes/models.json" > /dev/null
    for arm in independent joint; do
        for fold in {0..8}; do
            model="$out/models/$arm-$fold.d11"; cat "$prefixes/$arm-$fold.prefix" "$parent" > "$model"
            expected=$(jq -er --arg arm "$arm" --argjson fold "$fold" '.[]|select(.method==$arm and .fold==$fold)|.sha256' "$prefixes/models.json")
            test "$(digest "$model")" = "$expected"
        done
    done
    ;;
publish)
    upload=$(realpath "$1"); parent=$(realpath "$2"); receipts=$(realpath -m "$3")
    repo=caseyallard/uor-r4-store
    mkdir "$receipts"
    sum=$(digest "$upload/measured.tar.zst")
    rel="results/codex/joint-paired-margins-20261125-${sum:0:12}"
    hf="${UOR_HF_CLI:-$HOME/.local/bin/hf}"
    info=$("$hf" datasets info "$repo" --expand private,siblings,sha --json | jq -ec --arg prefix "$rel/" \
        'select(.private==true and (.siblings|type=="array"))|{revision:.sha,exists:any(.siblings[];.rfilename|startswith($prefix))}')
    if [[ $(jq -r .exists <<< "$info") == true ]]; then
        revision=$(jq -r .revision <<< "$info")
    else
        HF_HUB_DISABLE_PROGRESS_BARS=1 "$hf" upload "$repo" "$upload" "$rel" --repo-type dataset --private --commit-message 'Codex: joint prototype margins and verified ordinary replies' > "$receipts/upload.log"
        revision=$(rg -o "https://huggingface\\.co/datasets/$repo/commit/[0-9a-f]{40}" "$receipts/upload.log" | sort -u | sed 's|.*/||')
    fi
    [[ $revision =~ ^[0-9a-f]{40}$ ]]
    for name in measured.tar.zst MEMBERS.sha256 SHA256SUMS; do
        HF_HUB_DISABLE_PROGRESS_BARS=1 "$hf" download "$repo" "$rel/$name" --repo-type dataset --revision "$revision" --local-dir "$receipts/download" > /dev/null
        cmp "$upload/$name" "$receipts/download/$rel/$name"
    done
    bash "$0" verify "$receipts/download/$rel" "$parent" "$receipts/restored"
    total=$(du -b "$upload/"* | awk '{s+=$1}END{print s}')
    jq -n --arg revision "$revision" --arg path "$rel" --arg hash "$sum" --argjson bytes "$total" \
       '{revision:$revision,path:$path,bundle_sha256:$hash,bytes:$bytes,reconstructed_d11:18,pinned_download_verified:true}' > "$receipts/receipt.json"
    ;;
*) exit 2 ;;
esac
