#!/usr/bin/env bash
# Preserve a fractional-size D11 packet using the existing signed parent on Wick.
set -euo pipefail
test "$(hostname -s)" = wick
mode=${1:?pack, verify, or seal}
shift
sha() { sha256sum "$1" | cut -d' ' -f1; }
inventory() { (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum); }
check_models() {
    awk -F '\t' '
        NF != 4 || $1 !~ /^(capped|uncapped|matched|displaced)$/ || $2 !~ /^[0-8]$/ { bad=1 }
        { arms[$1]++; if (seen[$1 FS $2]++) bad=1 }
        END { for (arm in arms) if (arms[arm] != 9) bad=1; exit(bad || NR != 36) }
    ' "$1"
}
case "$mode" in
pack)
    run=$(realpath "$1"); parent=$(realpath "$2"); models=$(realpath "$3"); small=$(realpath "$4"); out=$(realpath -m "$5")
    test "$(findmnt -no FSTYPE --target "$run")" = zfs
    mkdir "$out" "$out/members" "$out/upload"
    m="$out/members"
    mkdir "$m/prefixes" "$m/measured"
    test "$(sha "$parent")" = 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
    sha "$parent" > "$m/parent.sha256"
    parent_bytes=$(stat -c %s "$parent")
    while IFS=$'\t' read -r arm fold relative expected; do
        [[ $arm =~ ^[a-z][a-z0-9-]*$ && $fold =~ ^[0-8]$ && $relative != /* && $relative != *..* && $expected =~ ^[[:xdigit:]]{64}$ ]]
        file="$run/$relative"; prefix="$m/prefixes/$arm-$fold"
        test ! -e "$prefix"
        bytes=$(stat -c %s "$file")
        test "$bytes" -gt "$parent_bytes"
        test "$(sha "$file")" = "$expected"
        tail -c "$parent_bytes" "$file" | cmp "$parent" -
        head -c "$((bytes-parent_bytes))" "$file" > "$prefix"
        printf '%s\t%s\t%s\t%s\n' "$arm" "$fold" "$bytes" "$expected" >> "$m/models.tsv"
    done < "$models"
    check_models "$m/models.tsv"
    while IFS= read -r relative; do
        [[ -n $relative && $relative != /* && $relative != *..* ]]
        test -f "$run/$relative"
        (cd "$run" && cp -L --parents -- "$relative" "$m/measured")
    done < "$small"
    inventory "$m" > "$out/upload/MEMBERS.sha256"
    tar -C "$m" --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -cf - . | zstd -q -T2 -15 -o "$out/upload/measurement.tar.zst"
    (cd "$out/upload" && sha256sum measurement.tar.zst MEMBERS.sha256 > SHA256SUMS)
    ;;
verify)
    packet=$(realpath "$1"); parent=$(realpath "$2"); out=$(realpath -m "$3")
    (cd "$packet" && sha256sum --quiet --strict -c SHA256SUMS)
    mkdir "$out" "$out/members" "$out/models"
    zstd -qdc "$packet/measurement.tar.zst" | tar -xf - -C "$out/members"
    inventory "$out/members" | cmp - "$packet/MEMBERS.sha256"
    test "$(cat "$out/members/parent.sha256")" = "$(sha "$parent")"
    check_models "$out/members/models.tsv"
    while IFS=$'\t' read -r arm fold bytes expected; do
        model="$out/models/$arm-$fold.d11"
        cat "$out/members/prefixes/$arm-$fold" "$parent" > "$model"
        test "$(stat -c %s "$model")" = "$bytes"
        test "$(sha "$model")" = "$expected"
        printf '%s\t%s\t%s\n' "$arm" "$fold" "$expected" >> "$out/reconstructed.tsv"
    done < "$out/members/models.tsv"
    ;;
seal)
    run=$(realpath "$1"); listing=$(realpath "$2"); dst=$(realpath -m "$3")
    mkdir "$dst" "$dst/payload"
    test "$(findmnt -no FSTYPE --target "$dst")" = zfs
    # The run list contains closed native outputs and occupied attempt receipts, free of build caches.
    while IFS= read -r relative; do
        [[ -n $relative && $relative != /* && $relative != *..* ]]
        (cd "$run" && cp -al --parents -- "$relative" "$dst/payload")
    done < "$listing"
    find "$dst/payload" -type l -printf '%P\t%l\n' | LC_ALL=C sort > "$dst/symlinks.tsv"
    if [[ -s $dst/symlinks.tsv ]]; then
        while IFS=$'\t' read -r relative target; do
            original="$run/$relative"
            test -f "$original"
            # Materialize only files from the sealed experiment or the research corpus.
            case "$(realpath "$original")" in /mnt/plexpool/uor-r4-corpus/*) ;; *) exit 1;; esac
            link="$dst/payload/$relative"; test -L "$link"; test "$(readlink "$link")" = "$target"
            cp -lL --remove-destination -- "$original" "$link"
        done < "$dst/symlinks.tsv"
    fi
    test -z "$(find "$dst/payload" -type l -print -quit)"
    inventory "$dst/payload" > "$dst/files.sha256"
    (cd "$dst/payload" && sha256sum --quiet --strict -c ../files.sha256)
    logical=$(find "$dst/payload" -type f -printf '%s\n' | awk '{n+=$1} END{printf "%.0f",n}')
    jq -n --arg manifest "$(sha "$dst/files.sha256")" --argjson n "$(wc -l < "$dst/files.sha256")" --argjson bytes "$logical" \
        '{files:$n,logical_bytes:$bytes,manifest_sha256:$manifest,verified:true}' > "$dst/receipt.json"
    ;;
*) exit 2 ;;
esac
