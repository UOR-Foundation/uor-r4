#!/usr/bin/env bash
# Store the new prefixes once and verify them against ordinary records after download.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
previous=$(realpath "$here/../codex-4278/store-wick.sh")
sha() { sha256sum "$1" | cut -d' ' -f1; }
test "$(hostname -s)" = wick
case ${1:?pack, publish, restore or replay} in
pack|restore)
    exec bash "$previous" "$@"
    ;;
publish)
    packet=$(realpath "${2:?sealed prefix packet}")
    parent=$(realpath "${3:?original signed D11}")
    out=$(realpath -m "${4:?unused receipt directory}")
    test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
    (cd "$packet" && sha256sum --strict --quiet -c SHA256SUMS)
    repo=caseyallard/uor-r4-store
    hf="$HOME/.local/bin/hf"
    bundle=$(sha "$packet/measurement.tar.zst")
    path="results/codex/within-prompt-scope-20261125-${bundle:0:12}"
    mkdir "$out"
    "$hf" datasets info "$repo" --json | jq -e 'select(.private==true)|{private}' > "$out/privacy.json"
    "$hf" upload "$repo" "$packet" "$path" --repo-type dataset \
        --commit-message '[codex] Preserve the within-prompt scope comparison and D11 prefixes' --format json > "$out/upload.json"
    revision=$("$hf" datasets info "$repo" --json | jq -er 'select(.private)|.sha')
    [[ $revision =~ ^[0-9a-f]{40}$ ]]
    "$hf" download "$repo" --repo-type dataset --revision "$revision" --include "$path/*" \
        --local-dir "$out/download" --quiet > "$out/download.log"
    for file in MEMBERS.sha256 SHA256SUMS measurement.tar.zst; do
        cmp "$packet/$file" "$out/download/$path/$file"
    done
    bash "$previous" restore "$out/download/$path" "$parent" "$out/restored"
    jq -n --arg revision "$revision" --arg path "$path" --arg repo "$repo" --arg archive "$bundle" \
        --arg sha "$(sha "$out/restored/restored.tsv")" --argjson bytes "$(du -bc "$packet/"* | awk 'END{print $1}')" \
        '{dataset:$repo,private:true,revision:$revision,path:$path,archive_sha256:$archive,upload_bytes:$bytes,
          reconstructed_d11:9,restored_list_sha256:$sha}' > "$out/receipt.json"
    ;;
replay)
    restored=$(realpath "${2:?nine restored D11s}")
    capture=$(realpath "${3:?sealed candidate capture}")
    panel=$(realpath "${4:?panel used by the candidate}")
    client=$(realpath "${5:?ordinary binary}")
    codec=$(realpath "${6:?signed codec}")
    out=$(realpath -m "${7:?unused receipt directory}")
    test "$(sha "$client")" = a4f89685e5bb252dba8892a1649c679c8b9d0c05898ea4d29b495cc546be81bc
    test "$(sha "$codec")" = a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
    (cd "$panel" && sha256sum --quiet --strict -c SHA256SUMS)
    (cd "$capture" && sha256sum --quiet --strict -c SHA256SUMS)
    mkdir "$out"
    awk -F '\t' '$2=="regress" || (($7=="scope") && !seen[$1 FS $2 FS $3]++)' "$capture/jobs.tsv" > "$out/cases.tsv"
    test -s "$out/cases.tsv"
    while IFS=$'\t' read -r arm cohort fold id model sidecar field plain; do
        model="$restored/fold-$fold.d11"
        raw="$capture/$arm/$cohort/trace/$id"
        args=(--discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48
            --script "$panel/$cohort/scripts/$id.json" --question-reader-trace)
        if [[ $field == scope ]]; then
            jq -e '.learned_field=="scope" and (has("affirmed") or has("excluded") or has("referenced")|not)' \
                "$raw.sidecar.json" > /dev/null
            args+=(--instruction-state-file "$raw.sidecar.json")
        else
            [[ $cohort == regress && $field == - && $sidecar == - ]]
        fi
        "$client" "${args[@]}" > "$out/$cohort-$id.json"
        cmp "$raw.json" "$out/$cohort-$id.json"
        printf '%s\t%s\t%s\t%s\n' "$cohort" "$fold" "$id" "$(sha "$raw.json")" >> "$out/identical.tsv"
    done < "$out/cases.tsv"
    (cd "$out" && sha256sum -- *.json *.tsv > SHA256SUMS)
    ;;
*) exit 64 ;;
esac
