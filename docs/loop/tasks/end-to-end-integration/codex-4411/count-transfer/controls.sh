#!/usr/bin/env bash
# These checks only write a synthetic fixture and run the adapter's grading controls.
set -euo pipefail
umask 077
here=$(dirname "$(realpath "$0")")
[[ $# == 3 ]] || { echo 'usage: controls.sh ADAPTER TOKENIZER NEW_OUTPUT' >&2; exit 2; }
adapter=$(realpath "$1")
tokenizer=$(realpath "$2")
out=$(realpath -m "$3")
mkdir "$out"
export CUDA_VISIBLE_DEVICES="" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
"$adapter" controls "$tokenizer" "$out/ordinary-controls"
printf '0\t2\t32\t4\n1\t2\t1\t4\nstop\teos\n' > "$out/match.tsv"
prefix=$(printf '\000\000\106\000' | sha256sum | cut -d' ' -f1)
jq -n --arg p "$prefix" '{prefix_sha256:$p,prefix_tokens:2,emitted_ids:[32,1],
     effective_orders:[2,2],winner_counts:[4,4],stop:"eos"}' > "$out/match.json"
compare(){
    jq -e -n --rawfile device "$1" --slurpfile ordinary "$2" \
        --arg prefix "$prefix" --argjson prefix_len 2 -f "$here/parity.jq"
}
compare "$out/match.tsv" "$out/match.json" > "$out/positive.json"
for field in prefix_sha256 emitted_ids effective_orders winner_counts stop; do
    jq --arg k "$field" '.[$k]=null' "$out/match.json" > "$out/wrong-$field.json"
    if compare "$out/match.tsv" "$out/wrong-$field.json" > "$out/wrong-$field.stdout" 2> "$out/wrong-$field.stderr"; then
        echo "false parity accepted for $field" >&2
        exit 1
    fi
done
sed $'s/stop\teos/stop\tcap/' "$out/match.tsv" > "$out/wrong-terminal.tsv"
if compare "$out/wrong-terminal.tsv" "$out/match.json" > "$out/wrong-terminal.stdout" 2> "$out/wrong-terminal.stderr"; then
    echo 'premature cap accepted' >&2
    exit 1
fi
jq -n '{schema:"uor-r4.4411-count-transfer-controls/1",ordinary_grade_controls:true,
    synthetic_cuda_trace_equivalence:true,wrong_prefix_ids_orders_counts_and_stop_refused:true,
    premature_cap_refused:true}' > "$out/result.json"
