#!/usr/bin/env bash
# Store one prefix per trained artifact. All nine models share the signed parent.
set -euo pipefail
test "$(hostname -s)" = wick
sha() { sha256sum "$1" | cut -d' ' -f1; }
base_sha=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
repo=caseyallard/uor-r4-store
hfbin="$HOME/.local/bin/hf"
mode=${1:?pack, restore, or publish}
shift
case "$mode" in
pack)
    models=$(realpath "${1:?nine packed models}")
    parent=$(realpath "${2:?original signed D11}")
    evidence=$(realpath "${3:?compact measured evidence directory}")
    out=$(realpath -m "${4:?new packet directory}")
    test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
    test "$(sha "$parent")" = "$base_sha"
    mkdir "$out" "$out/members" "$out/upload" "$out/members/prefixes"
    cp -a "$evidence" "$out/members/evidence"
    cp "$models/manifest.jsonl" "$out/members/models.jsonl"
    jq -es 'length==9 and (map(.fold)|sort)==[0,1,2,3,4,5,6,7,8] and
      all(.[];.parent_sha256=="'"$base_sha"'")' "$models/manifest.jsonl" >/dev/null
    parent_size=$(stat -c %s "$parent")
    for fold in {0..8}; do
        file="$models/fold-$fold/ordered-all.d11"
        read -r size expected < <(jq -r --argjson fold "$fold" 'select(.fold==$fold)|[.bytes,.sha256]|@tsv' "$models/manifest.jsonl")
        test "$(sha "$file")" = "$expected"
        test "$(stat -c %s "$file")" = "$size"
        test "$size" -gt "$parent_size"
        tail -c "$parent_size" "$file" | cmp "$parent" -
        head -c "$((size-parent_size))" "$file" > "$out/members/prefixes/fold-$fold"
    done
    (cd "$out/members" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$out/upload/MEMBERS.sha256"
    (cd "$out/members" && tar --sort=name --mtime=@0 --owner=0 --group=0 -cf - .) | zstd -q -9 -o "$out/upload/measurement.tar.zst"
    (cd "$out/upload" && sha256sum measurement.tar.zst MEMBERS.sha256 > SHA256SUMS)
    ;;
restore)
    packet=$(realpath "${1:?packet containing SHA256SUMS}")
    parent=$(realpath "${2:?original signed D11}")
    out=$(realpath -m "${3:?unused destination}")
    test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
    (cd "$packet" && sha256sum --strict --quiet -c SHA256SUMS)
    test "$(sha "$parent")" = "$base_sha"
    mkdir "$out" "$out/members" "$out/models"
    zstd -qdc "$packet/measurement.tar.zst" | tar -xf - -C "$out/members"
    (cd "$out/members" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
        cmp - "$packet/MEMBERS.sha256"
    for fold in {0..8}; do
        full="$out/models/fold-$fold.d11"
        cat "$out/members/prefixes/fold-$fold" "$parent" > "$full"
        actual=$(sha "$full")
        jq -se --argjson fold "$fold" --arg sum "$actual" --argjson bytes "$(stat -c %s "$full")" \
            '[.[]|select(.fold==$fold and .sha256==$sum and .bytes==$bytes)]|length==1' "$out/members/models.jsonl" >/dev/null
        printf '%s\t%s\n' "$fold" "$actual" >> "$out/restored.tsv"
    done
    ;;
publish)
    packet=$(realpath "${1:?new compact packet}")
    parent=$(realpath "${2:?signed parent}")
    receipt=$(realpath -m "${3:?new restore receipt}")
    test "$(findmnt -no FSTYPE --target "$(dirname "$receipt")")" = zfs
    mkdir "$receipt"
    bundle=$(sha "$packet/measurement.tar.zst")
    path="results/codex/bound-instruction-20261125-${bundle:0:12}"
    "$hfbin" datasets info "$repo" --json | jq -e '{private} | select(.private==true)' > "$receipt/privacy.json"
    "$hfbin" upload "$repo" "$packet" "$path" --repo-type dataset \
       --commit-message '[codex] Store compact bound instruction research artifacts' --format json > "$receipt/upload.json"
    revision=$("$hfbin" datasets info "$repo" --json | jq -er 'select(.private) | .sha')
    [[ $revision =~ ^[0-9a-f]{40}$ ]]
    "$hfbin" download "$repo" --repo-type dataset --revision "$revision" --include "$path/*" \
       --local-dir "$receipt/download" --quiet > "$receipt/download.log"
    bash "$0" restore "$receipt/download/$path" "$parent" "$receipt/restored"
    jq -n --arg dataset "$repo" --arg path "$path" --arg revision "$revision" --arg archive "$bundle" \
        --argjson bytes "$(stat -c %s "$packet/measurement.tar.zst")" \
        --arg recovered "$(sha "$receipt/restored/restored.tsv")" \
        '{private:true,dataset:$dataset,path:$path,revision:$revision,archive_sha256:$archive,
          compressed_bytes:$bytes,reconstructed_d11:9,verified_model_list_sha256:$recovered}' > "$receipt/receipt.json"
    ;;
*) exit 2 ;;
esac
