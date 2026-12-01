#!/usr/bin/env bash
set -euo pipefail
umask 077

if [[ $# != 5 ]]; then
  printf 'usage: bash replay.sh VALIDATOR TOKENIZER BLIND GRADE NEW_OUTPUT_DIRECTORY\n' >&2
  exit 2
fi
validator=$(realpath -e -- "$1")
tokenizer=$(realpath -e -- "$2")
blind=$(realpath -e -- "$3")
grade=$(realpath -e -- "$4")
out=$5
mkdir -m 700 -- "$out"

"$validator" "$tokenizer" "$blind" "$grade" > "$out/coverage.json"
jq '.[0].mentions[0].tokens[0] += 1' "$grade" > "$out/wrong-endpoint.json"
jq 'first(to_entries[] | select(any(.value.facts[]; .assertion == "unendorsed_quote")) | .key) as $row
    | first(.[$row].facts | to_entries[] | select(.value.assertion == "unendorsed_quote") | .key) as $fact
    | .[$row].facts[$fact].assertion = "direct"' "$grade" > "$out/relabeled-quote.json"
jq '.[0].group as $group | first(.[] | select(.group != $group) | .group) as $other
    | .[0].group = $other' "$grade" > "$out/wrong-group.json"

refuse() {
  local test=$1 reason=$2
  if "$validator" "$tokenizer" "$blind" "$out/$test.json" > "$out/$test.stdout" 2> "$out/$test.stderr"; then
    printf '%s unexpectedly passed\n' "$test" >&2
    exit 1
  fi
  [[ ! -s "$out/$test.stdout" ]]
  if ! rg -Fq -- "$reason" "$out/$test.stderr"; then
    printf '%s failed at the wrong validator gate\n' "$test" >&2
    cat "$out/$test.stderr" >&2
    exit 1
  fi
  printf '%s\trefused\t%s\n' "$test" "$reason"
}

{
  refuse wrong-endpoint 'wrong original token endpoints'
  refuse relabeled-quote 'assertion text disagrees with provenance'
  refuse wrong-group 'group identity'
} > "$out/corruption-controls.tsv"
cat "$out/corruption-controls.tsv"
