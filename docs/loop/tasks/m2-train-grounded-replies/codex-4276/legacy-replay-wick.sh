#!/usr/bin/env bash
# Verify the new ordinary client against the exact old reader artifacts.
set -euo pipefail
source "${1:?registered ordinary paths}"
new_client=$(realpath "${2:?qualified relation client}")
out=$(realpath -m "${3:?new control directory}")
on_wick
verify_chain
mkdir "$out"
export UOR_ROLE_ACTION_WORKERS=1
for comparator in signed joint; do
    if [[ $comparator == signed ]]; then
        model=$signed_model
        original="$joint/eval/baseline-regress-v1/raw"
    else
        model="$joint/models-v1/joint/fold-8/ordered-all.d11"
        original="$joint/eval/joint-regress-v1/raw"
    fi
    (cd "$original" && sha256sum --strict --quiet -c raw.sha256)
    bash "$recipe/capture-wick.sh" "$frozen" regress "$new_client" "$model" "$codec" "$out/$comparator"
    cmp "$original/rows.jsonl" "$out/$comparator/rows.jsonl"
    rows=$(wc -l < "$original/rows.jsonl"); test "$rows" = 16
    sum=$(sha256sum "$out/$comparator/rows.jsonl" | cut -d' ' -f1)
    files=0
    while IFS= read -r -d '' rel; do
        cmp "$original/$rel" "$out/$comparator/$rel"
        files=$((files+1))
    done < <(cd "$original" && find plain trace replay -type f -name '*.json' -print0)
    test "$files" -ge 32
    printf '%s\t%s\t%s\t%s\n' "$comparator" "$rows" "$files" "$sum" >> "$out/identical.tsv"
done
sha256sum "$client" "$new_client" "$codec" "$out/identical.tsv" > "$out/receipt.sha256"
