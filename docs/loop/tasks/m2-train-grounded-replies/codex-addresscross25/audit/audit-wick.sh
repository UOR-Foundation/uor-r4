#!/usr/bin/env bash
set -euo pipefail
umask 077

run=$(realpath "${1:?Wick run root}")
output=$(realpath -m "${2:?new independent audit directory}")
recipe=$(realpath "$(dirname "$0")")
panel="$run/panel/frozen"
raw="$run/raw"

test -f "$raw/end.utc"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$raw" && sha256sum --strict --quiet -c streams.sha256)
for anchor in anchor.ordinary anchor.correct; do
    (cd "$run/$anchor" && sha256sum --strict --quiet -c anchor.sha256)
done
mkdir "$output"
mkdir "$output/rows"
sha256sum "$panel/freeze.sha256" "$raw/streams.sha256" "$raw/end.utc" \
    "$run"/anchor.{ordinary,correct}/anchor.sha256 "$recipe"/{audit-wick.sh,row.jq,summary.jq} > "$output/input.sha256"

arms=(stock baseline)
for first in native question declaration; do
    for successor in native generated wrong-user; do
        arms+=("$first-$successor")
    done
done
for cohort in fresh regress historical; do
    sites=/dev/null
    if [[ $cohort == fresh ]]; then sites="$panel/fresh/address-loci.json"; fi
    for arm in "${arms[@]}"; do
        source_dir="$raw/$cohort/$arm"
        (cd "$source_dir" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        case "$arm" in
            stock) signed="$run/anchor.ordinary/$cohort.raw" ;;
            baseline) signed="$run/anchor.correct/$cohort.raw" ;;
            *) signed= ;;
        esac
        if [[ -n $signed ]]; then
            (cd "$signed" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
            for view in plain trace replay; do diff -qr "$signed/$view" "$source_dir/$view"; done
        fi
        while IFS= read -r id; do
            for view in plain trace replay; do test "$(<"$source_dir/$view/$id.exit")" = 0; done
            cmp "$source_dir/trace/$id.json" "$source_dir/replay/$id.json"
            cmp "$source_dir/trace/$id.txt" "$source_dir/replay/$id.txt"
            cmp <(jq -S . "$source_dir/plain/$id.json") \
                <(jq -S 'del(.turns[].question_reader_trace)' "$source_dir/trace/$id.json")
        done < "$panel/$cohort/runtime-ids.txt"
        jsonl="$output/rows/$cohort.$arm.jsonl"
        jq -ce --arg group "$cohort" --arg arm "$arm" --slurpfile references "$panel/$cohort/reference.json" \
            --slurpfile sites "$sites" -f "$recipe/row.jq" "$source_dir/trace/"*.json > "$jsonl"
        cmp <(LC_ALL=C sort "$panel/$cohort/runtime-ids.txt") <(jq -r .id "$jsonl" | LC_ALL=C sort)
    done
done

jq -se -f "$recipe/summary.jq" "$output/rows/"*.jsonl > "$output/summary.json"
artifact=$(awk 'NR==2 {print $1}' "$panel/fixed.sha256")
tokenizer=$(awk 'NR==3 {print $1}' "$panel/fixed.sha256")
jq -e --arg artifact "$artifact" --arg tokenizer "$tokenizer" '
    .identity.artifact==$artifact and .identity.tokenizer==$tokenizer and
    .identity.reader=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
    all(.parity[]; (.failures|length)==0) and (.isolation_failures|length)==0 and
    (.successor_native_disagreements|length)==0 and
    all(.arms[]|select(.cohort=="fresh"); .overall.first.pairs==64 and .overall.returned.pairs==64)
' "$output/summary.json" > "$output/controls.check"
(cd "$output" && sha256sum input.sha256 controls.check summary.json rows/*.jsonl > audit.sha256)
