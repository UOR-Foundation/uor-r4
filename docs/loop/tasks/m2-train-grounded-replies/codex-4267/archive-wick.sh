#!/usr/bin/env bash
# Store the sealed data and executable inputs on Wick. Publish only compact measurement evidence.
set -euo pipefail
digest() { sha256sum "$1" | cut -d' ' -f1; }
manifest() { (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum); }
recipe=$(realpath "$(dirname "$0")")
mode=${1:?seal, pack, verify, or publish}
shift
case "$mode" in
seal)
    test "$#" -eq 6
    run=$(realpath "$1")
    fit=$(realpath "$2")
    finite=$(realpath "$3")
    instrument=$(realpath "$4")
    measured=$5
    out=$(realpath -m "$6")
    test "$(findmnt -no FSTYPE --target "$run")" = zfs
    test -s "$fit/train.json" && test -s "$run/identity/PRE-RUN.md"
    (cd "$run/signed" && sha256sum --strict --quiet -c SHA256SUMS)
    mkdir "$out" "$out/payload"
    data="$out/payload"
    cp -al "$run/signed" "$data/signed"
    cp -al "$run/authority" "$data/authority"
    cp -al "$run/panel/frozen" "$data/panel"
    cp -al "$run/panel/train-v1" "$data/train"
    cp -al "$run/identity" "$data/identity"
    cp -al "$run/launches" "$data/launches"
    cp -al "$run/panel/signed-stock-client-check-v1" "$data/stock-client-check"
    cp -al "$fit" "$data/fit"
    cp -al "$finite" "$data/finite"
    cp -al "$instrument" "$data/instrument"
    if [[ "$measured" != - ]]; then
        test -s "$measured/complete.utc"
        cp -al "$measured" "$data/ordinary"
    fi
    if [[ -d "$run/device-replay" ]]; then cp -al "$run/device-replay" "$data/device-replay"; fi
    test -z "$(find "$data" ! -type f ! -type d -print -quit)"
    manifest "$data" > "$out/files.sha256"
    (cd "$data" && sha256sum --strict --quiet -c "$out/files.sha256")
    ;;
pack)
    test "$#" -eq 2
    archive=$(realpath "$1")
    packet=$(realpath -m "$2")
    data="$archive/payload"
    mkdir "$packet" "$packet/members" "$packet/upload"
    members="$packet/members"
    cp "$archive/files.sha256" "$members/zfs-files.sha256"
    cp -a "$data/identity" "$members/identity"
    mkdir "$members"/{fit,finite,panel,instrument,prefixes}
    cp "$data/fit"/*.json "$members/fit/"
    (cd "$data/fit" && find . -mindepth 2 -type f -name operational.json -exec cp --parents '{}' "$members/fit/" \;)
    cp "$data/panel"/{design.json,freeze.sha256} "$members/panel/"
    cp "$data/instrument"/*.sha256 "$members/instrument/"
    (cd "$data/finite" && find . -type f -name '*.json' -exec cp --parents '{}' "$members/finite/" \;)
    parent="$data/signed/parent.d11"
    stat -c %s "$parent" > "$members/prefixes/parent-size.txt"
    digest "$parent" > "$members/prefixes/parent-sha256.txt"
    while read -r arm hash; do
        model="$data/fit/$arm.d11"
        test "$(digest "$model")" = "$hash"
        size=$(stat -c %s "$model")
        base=$(stat -c %s "$parent")
        test "$size" -gt "$base"
        cmp "$parent" <(tail -c "$base" "$model")
        head -c "$((size-base))" "$model" > "$members/prefixes/$arm.prefix"
    done < <(jq -r '.artifacts[] | [.arm,.sha256] | @tsv' "$data/fit/train.json")
    cp "$recipe/archive-wick.sh" "$members/"
    manifest "$members" > "$packet/upload/MEMBERS.sha256"
    (cd "$members" && tar --sort=name --mtime='1970-01-01 UTC' --owner=0 --group=0 --numeric-owner -cf - .) |
        zstd -q -T2 -3 -o "$packet/upload/measured.tar.zst"
    (cd "$packet/upload" && sha256sum MEMBERS.sha256 measured.tar.zst > SHA256SUMS)
    ;;
verify)
    test "$#" -eq 3
    upload=$(realpath "$1")
    parent=$(realpath "$2")
    restored=$(realpath -m "$3")
    (cd "$upload" && sha256sum --strict --quiet -c SHA256SUMS)
    mkdir "$restored" "$restored/members" "$restored/models"
    zstd -qdc "$upload/measured.tar.zst" | tar -xf - -C "$restored/members"
    members="$restored/members"
    manifest "$members" | cmp "$upload/MEMBERS.sha256" -
    test "$(digest "$parent")" = "$(cat "$members/prefixes/parent-sha256.txt")"
    while read -r arm hash; do
        cat "$members/prefixes/$arm.prefix" "$parent" > "$restored/models/$arm.d11"
        test "$(digest "$restored/models/$arm.d11")" = "$hash"
    done < <(jq -r '.artifacts[] | [.arm,.sha256] | @tsv' "$members/fit/train.json")
    ;;
publish)
    test "$#" -eq 4
    upload=$(realpath "$1")
    parent=$(realpath "$2")
    repo=$3
    receipts=$(realpath -m "$4")
    mkdir "$receipts"
    hf datasets info "$repo" --expand private --json | jq -e '.private == true' >/dev/null
    sum=$(digest "$upload/measured.tar.zst")
    rel="results/codex/instruction-admission-phase-20261125-${sum:0:12}"
    HF_HUB_DISABLE_PROGRESS_BARS=1 hf upload "$repo" "$upload" "$rel" --repo-type dataset --private \
        --commit-message "Codex: measured instruction admission and phase selection" > "$receipts/upload.log"
    url=$(rg -o "https://huggingface\\.co/datasets/$repo/commit/[a-f0-9]{40}" "$receipts/upload.log" | sort -u)
    revision=${url##*/}
    [[ $revision =~ ^[0-9a-f]{40}$ ]]
    hf datasets info "$repo" --revision "$revision" --expand private,sha --json |
        jq -e --arg rev "$revision" '.private==true and .sha==$rev' >/dev/null
    bytes=0
    for name in MEMBERS.sha256 SHA256SUMS measured.tar.zst; do
        hf download "$repo" "$rel/$name" --repo-type dataset --revision "$revision" --local-dir "$receipts/download" >/dev/null
        cmp "$upload/$name" "$receipts/download/$rel/$name"
        bytes=$((bytes + $(stat -c%s "$upload/$name")))
    done
    bash "$recipe/archive-wick.sh" verify "$receipts/download/$rel" "$parent" "$receipts/restored"
    jq -n --arg revision "$revision" --arg path "$rel" --arg packet "$sum" --argjson bytes "$bytes" \
        '{revision:$revision,path:$path,private:true,bytes:$bytes,sha256:$packet,files:3,downloaded_and_verified:true}' \
        > "$receipts/result.json"
    ;;
*) exit 2 ;;
esac
