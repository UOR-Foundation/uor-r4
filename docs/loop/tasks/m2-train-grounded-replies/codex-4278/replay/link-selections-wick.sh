#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
if [[ ${1:-} == --self-test ]]; then
    jq -ne -L "$here" -f "$here/link-selections-fixtures.jq"
    exit
fi

study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
fit="$study/fit-readback-v1"
panel="$study/panel-v3"
models="$study/fit-physical-v1/models"
fit_hash=23d8c14efbfa562b2589c1d075e1b82bb39ce224f3d1cd3b68bc81439865571b
panel_hash=3aeb205388d3c62d7599f792d62c2532ef4b79d1751319519b86983337a23b3b
models_hash=ea2a5bef2f9837749290cd1633327219b8fdd54e5e4509e29f685dac2b0cf5a9
client_hash=a4f89685e5bb252dba8892a1649c679c8b9d0c05898ea4d29b495cc546be81bc

digest() { sha256sum "$1" | cut -d' ' -f1; }
verify_words() {
    local directory="$1" reference="$2" expected="$3"
    (cd "$directory" && sha256sum --strict --quiet -c READBACK.sha256)
    cmp "$directory/rust.words" "$directory/device.words"
    test "$(stat -c %s "$directory/device.words")" = "$((expected * 4 * 29 * 4))"
    jq -e --arg reference "$(digest "$reference")" '.reference_sha256==$reference' "$directory/rust.json" >/dev/null
    cmp <(jq -rs -L "$here" 'include "link-selections"; fit_words' "$directory/rust.jsonl") \
        <(od --endian=little -An -v -tu4 "$directory/device.words" | awk '{for (i=1;i<=NF;i++) print $i}')
}

test "$(hostname -s)" = wick
test "$(digest "$panel/SHA256SUMS")" = "$panel_hash"
test "$(digest "$models/PACK.sha256")" = "$models_hash"
(cd "$panel" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$models" && sha256sum --strict --quiet -c PACK.sha256)

kind=full
panel_inputs=("$panel/SHA256SUMS")
cohorts=(dev natural)
modes=('learned all -' 'learned-scope scope scope' 'learned-first-role first_role first_role' 'learned-pending pending pending')
fit_rows=2560
case ${1:-} in
    --preflight) kind=preflight; shift ;;
    --complement)
        kind=complement
        fit=$(realpath "${2:?sealed complement field readback}")
        complement=$(realpath "${3:?sealed stock-bound complementary panel}")
        design="$study/panel-v5-complement-design"
        design_hash=10c2318345e6bcb953a84c0d06ec3eddcec8aeba11cec73f35b339ed8266f935
        [[ $fit == "$study"/fit-complement-readback-* && $complement == "$study"/panel-v*-complement ]]
        test "$(digest "$design/SHA256SUMS")" = "$design_hash"
        (cd "$design" && sha256sum --strict --quiet -c SHA256SUMS)
        (cd "$complement" && sha256sum --strict --quiet -c SHA256SUMS)
        jq -e -s '
            (.[0]|map(.id)|sort) as $original |
            (.[1]|map(.id)|sort) as $new |
            ($original|unique|length)==128 and ($new|unique|length)==128 and
            (.[1]|map(.complement_of)|sort)==$original and
            (($original+$new)|unique|length)==256 and
            (.[1]|map(del(.stock)))==.[2]
        ' "$panel/natural/reference.json" "$complement/natural/reference.json" "$design/natural/reference.json" >/dev/null
        panel=$complement
        panel_hash=$(digest "$panel/SHA256SUMS")
        panel_inputs+=("$design/SHA256SUMS" "$panel/SHA256SUMS")
        cohorts=(natural)
        modes=('learned all -')
        fit_rows=512
        shift 3
        ;;
esac
if [[ $kind != complement ]]; then
    test "$(digest "$fit/SHA256SUMS")" = "$fit_hash"
fi
(cd "$fit" && sha256sum --strict --quiet -c SHA256SUMS)
if [[ $kind != complement ]]; then
    verify_words "$fit/dev" "$panel/dev/reference.json" 512
fi
verify_words "$fit/natural" "$panel/natural/reference.json" 128
if [[ ${1:-} == --fit-only ]]; then
    printf '%s\n' '{"fit_rows":2560,"cuda_words":74240,"cuda_word_bytes":296960}'
    exit
fi
capture=$(realpath "${1:?sealed ordinary learned capture}")
out=$(realpath -m "${2:?new link receipt directory}")
[[ $capture == "$study"/capture-* && $out == "$study"/link-selections-* ]]
test -s "$capture/complete.utc"
(cd "$capture" && sha256sum --strict --quiet -c SHA256SUMS)
test "$(awk 'NR==1 {print $1}' "$capture/dispatch.sha256")" = "$client_hash"
grep -Fqx "$panel_hash  $panel/SHA256SUMS" "$capture/dispatch.sha256"
mkdir "$out"
sha256sum "$fit/SHA256SUMS" "${panel_inputs[@]}" "$models/PACK.sha256" "$capture/SHA256SUMS" \
    "$here/link-selections.jq" "$here/link-selections-fixtures.jq" "$0" > "$out/inputs.sha256"

for cohort in "${cohorts[@]}"; do
    for mode in "${modes[@]}"; do
        read -r arm fit_arm field <<< "$mode"
        lane="$capture/$arm/$cohort"
        expected=512
        if [[ $cohort == natural ]]; then expected=128; fi
        if [[ $kind == preflight ]]; then
            expected=8
            if [[ $cohort == dev && $arm == learned ]]; then expected=40; fi
        fi
        test "$(cat "$lane/processes.ok")" = true
        enrolled="$out/$arm-$cohort.tsv"
        awk -F '\t' -v arm="$arm" -v cohort="$cohort" -v field="$field" -v models="$models" -v panel="$panel" '
            $1==arm && $2==cohort {
                if ($5!=models "/fold-" $3 "/ordered-all.d11" || $7!=field) exit 2
                if (field=="-" && ($6!="-" || $8!=1)) exit 3
                if (field!="-" && $6!=panel "/" cohort "/states/correct/" $4 ".json") exit 4
                print $3 "\t" $4
            }' "$capture/jobs.tsv" > "$enrolled"
        test "$(wc -l < "$enrolled")" -eq "$expected"
        if [[ $kind == preflight ]]; then
            awk 'NR==FNR {include[$0]=1; next} $0 in include' "$enrolled" "$panel/$cohort/jobs.tsv" | cmp - "$enrolled"
        else
            cmp "$enrolled" "$panel/$cohort/jobs.tsv"
        fi
        jq -ne -L "$here" --arg arm "$arm" --arg fit_arm "$fit_arm" --arg cohort "$cohort" \
            --argjson expected "$expected" --slurpfile raw "$lane/rows.jsonl" \
            --slurpfile fit "$fit/$cohort/rust.jsonl" --slurpfile refs "$panel/$cohort/reference.json" \
            --slurpfile models "$models/manifest.jsonl" --rawfile enrolled "$enrolled" '
                include "link-selections";
                [$enrolled|split("\n")[]|select(length>0)|split("\t")|.[1]] as $ids |
                INDEX($ids[];.) as $selected |
                insist([$raw[].id]==$ids; "raw traces do not match the enrolled IDs in order") |
                link($raw;($fit|map(select($selected[.id]!=null)));
                    ($refs[0]|map(select($selected[.id]!=null)));$models;$arm;$fit_arm;$cohort;$expected)
            ' \
            > "$out/$arm-$cohort.json"
    done
done

jq -se --arg kind "$kind" --argjson fit_rows "$fit_rows" '
    def counts(f): group_by(f) | map({key:(.[0]|f),value:length}) | from_entries;
    {kind:$kind, conversations: (map(length)|add), field_selections: (3*(map(length)|add)),
     sealed_fit_cuda_words: ($fit_rows*29), linked_fit_cuda_words: (29*(map(length)|add)),
     lanes: map({arm:.[0].arm,cohort:.[0].cohort,conversations:length,
       carrier_status:counts(.carrier_status), terminal:counts(.terminal),
       stock_reader_returns:(map(select(.returned_stock_reader))|length),
       stock_reader_retries:(map(select(.fallback_retry))|length),
       source_bound_writer_steps:(map(select(.carrier_status!="native_fallback")|.writer_steps)|add // 0),
       native_writer_steps:(map(select(.carrier_status=="native_fallback")|.writer_steps)|add // 0),
       with_verified_first_copy:(map(select(.verified_first_copy!=null))|length),
       with_original_third_release:(map(select(.original_third_release!=null))|length),
       field_status:[range(3) as $i | counts(.selections[$i].status)]})}' \
    "$out"/learned-*.json > "$out/summary.json"
(cd "$out" && sha256sum inputs.sha256 learned-*.json learned-*.tsv summary.json > SHA256SUMS)
cat "$out/summary.json"
