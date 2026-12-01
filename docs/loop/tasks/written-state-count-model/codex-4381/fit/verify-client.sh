#!/usr/bin/env bash
# Exercise a fresh ordinary client against the finite dialogue and pinned table reader.
set -euo pipefail
umask 077
[[ $# == 4 ]] || { echo 'usage: verify-client.sh UOR_CHAT QUALIFIED_TABLE FINITE_FIXTURE FRESH_OUT' >&2; exit 64; }
cli=$(realpath -e "$1")
table=$(realpath -e "$2")
fixture=$(realpath -e "$3")
out=$(realpath -m "$4")
[[ "$out" != "$fixture" && "$out" != "$fixture/"* ]]
mkdir "$out"
cd "$out"
hash() { sha256sum "$1" | cut -d' ' -f1; }
run() { "$cli" --exact-suffix "$1" --messages "$2" --manifest-sha256 "$3" --max-tokens "$4" --trace-file "$5"; }
prompt=$(<"$fixture/prefix.csv")
prefix_pin=$(hash "$fixture/prefix.u16le")
for sample in eos cap miss; do
    case "$sample" in
        eos) model="$fixture/good"; cap=2 ;;
        cap) model="$fixture/good"; cap=1 ;;
        miss) model="$fixture/miss"; cap=2 ;;
    esac
    run "$model" "$fixture/messages.json" "$(hash "$model/manifest.json")" "$cap" "$sample.trace" > "$sample.reply"
    "$table" read "$model/table.bin" "$cap" 1 "$prompt" > "$sample.expected"
    jq -er '.emitted_ids as $id | .effective_orders as $order | .winner_counts as $votes |
        [$id | keys[] | . as $i | [$i,$order[$i],$id[$i],$votes[$i] ] | @tsv][] , (["stop",.stop] | @tsv)' \
        "$sample.trace" > "$sample.actual"
    cmp "$sample.expected" "$sample.actual"
    jq -e --arg pin "$prefix_pin" --arg stop "$sample" '
        .prefix_sha256 == $pin and .stop == $stop
        and .binding_ns > 0 and .prefill_ns > 0 and .decode_ns > 0
    ' "$sample.trace" >/dev/null
done
printf X | cmp - eos.reply
printf X | cmp - cap.reply
test ! -s miss.reply
"$cli" --help | grep -Fq -- '--discrete P4'
reject() {
    local label=$1
    shift
    if run "$@" > "$label.stdout" 2> "$label.stderr"; then
        echo "unexpected success: $label" >&2
        exit 1
    fi
    printf '%s refused\n' "$label"
}
good_pin=$(hash "$fixture/good/manifest.json")
reject bad-role "$fixture/good" "$fixture/bad-role.json" "$good_pin" 2 bad-role.trace
reject wrong-pin "$fixture/good" "$fixture/messages.json" "$prefix_pin" 2 wrong-pin.trace
for defect in bad-table bad-tokenizer symlink; do
    reject "$defect" "$fixture/$defect" "$fixture/messages.json" "$good_pin" 2 "$defect.trace"
done
before=$(hash eos.trace)
reject existing-trace "$fixture/good" "$fixture/messages.json" "$good_pin" 2 eos.trace
test "$before" = "$(hash eos.trace)"
test -z "$(find . -maxdepth 1 -name '*.trace' ! -name eos.trace ! -name cap.trace ! -name miss.trace -print)"
sha256sum "$cli" "$table"
