#!/usr/bin/env bash
set -euo pipefail
umask 077

run=$(realpath "${1:?Wick run root}")
output=$(realpath -m "${2:?new audit output directory}")
recipe=$(realpath "$(dirname "$0")")
panel="$run/panel/frozen"
raw="$run/raw"

test -f "$raw/end.utc"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$raw" && sha256sum --strict --quiet -c streams.sha256)
for anchor in anchor.stock anchor.recovered; do
    (cd "$run/$anchor" && sha256sum --strict --quiet -c anchor.sha256)
done
mkdir "$output"
mkdir "$output/rows"
sha256sum "$panel/freeze.sha256" "$raw/streams.sha256" "$raw/end.utc" \
    "$run"/anchor.{stock,recovered}/anchor.sha256 "$recipe"/{audit-wick.sh,raw.jq,events.jq,grade.jq,projection.jq,summary.jq} > "$output/input.sha256"

arms=(stock baseline)
for source in native job home; do
    for release in native correct swapped; do arms+=("$source-$release"); done
done
for group in fresh regress stops; do
    ids="$panel/$group/runtime-ids.txt"
    references="$panel/$group/reference.json"
    for arm in "${arms[@]}"; do
        source_dir="$raw/$group/$arm"
        (cd "$source_dir" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
        case "$arm" in
            stock) signed="$run/anchor.stock/$group.raw" ;;
            baseline) signed="$run/anchor.recovered/$group.raw" ;;
            *) signed= ;;
        esac
        if [[ -n $signed ]]; then
            (cd "$signed" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
            for view in plain trace replay; do diff -qr "$signed/$view" "$source_dir/$view"; done
        fi
        while IFS= read -r id; do
            if [[ ! $id =~ ^((prior|current)-)?[0-9a-f]{64}$ ]]; then
                printf 'Unexpected frozen case ID in %s: %s\n' "$group" "$id" >&2
                exit 1
            fi
            for view in plain trace replay; do test "$(<"$source_dir/$view/$id.exit")" = 0; done
            cmp "$source_dir/trace/$id.txt" "$source_dir/replay/$id.txt"
            cmp "$source_dir/trace/$id.json" "$source_dir/replay/$id.json"
        done < "$ids"
        case "$arm" in stock|baseline) checked=true ;; *) checked=false ;; esac
        jsonl="$output/rows/$group.$arm.jsonl"
        jq -nce -L "$recipe" --arg group "$group" --arg arm "$arm" --argjson signed_checked "$checked" \
            --slurpfile references "$references" -f "$recipe/grade.jq" "$source_dir"/{plain,trace,replay}/*.json > "$jsonl"
        cmp <(LC_ALL=C sort "$ids") <(jq -r .id "$jsonl" | LC_ALL=C sort)
    done
    jq -nc -L "$recipe" -f "$recipe/projection.jq" "$raw/$group"/{baseline,native-native}/trace/*.json \
        > "$output/$group.baseline-projection.jsonl"
    cmp <(LC_ALL=C sort "$ids") <(jq -r .id "$output/$group.baseline-projection.jsonl" | LC_ALL=C sort)
done

jq -se -L "$recipe" -f "$recipe/summary.jq" "$output/rows/"*.jsonl > "$output/summary.json"
jq -se 'all(.[];.equal) and length==160' "$output/"*.baseline-projection.jsonl > "$output/baseline-projection.check"
jq -e '
  .identity==["2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302",
    "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b",
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"] and
  all(.signed_identity[];.scheduled==.matched) and
  all([.earlier_history_failures,.no_op_failures,.source_isolation_failures,.release_isolation_failures][]; length==0)
' "$output/summary.json" > "$output/controls.check"
(cd "$output" && sha256sum input.sha256 controls.check summary.json baseline-projection.check \
    *.baseline-projection.jsonl rows/*.jsonl > audit.sha256)
