#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}"); out=$(realpath -m "${2:?new smoke directory}"); mkdir "$out"; cd "$out"
bin="$r/build/target/release/uor-chat"; old="$(dirname "$r")/20261124-codex-hometransfer/ordinary"
mapfile -t fixed < <(awk '{print $2}' "$old/panel/fixed.sha256")
args=(--discrete "${fixed[1]}" --tokenizer "${fixed[2]}" --protocol 2 --max-tokens 48)
id=$(jq -r '.[0].id' "$old/panel/roles/reference.json")
cp "$old/panel/roles/scripts/$id.json" two.json
jq '.turns=[.turns[1]]' two.json > one.json
user=$(jq -r '.turns[0].user' one.json)
"$bin" "${args[@]}" --script one.json --question-reader-role --question-reader-cursor --question-reader-pair-agreement --question-reader-trace > script.json
"$bin" "${args[@]}" --say "$user" --question-reader-cursor --question-reader-role --question-reader-trace > say.json
jq -en --slurpfile a script.json --slurpfile b say.json '
  ($a[0].turns[0].question_reader_trace.selection=="question_role_and_cursor") and
  ($a[0].turns[0].reply_ids==$b[0].generated_ids) and
  ($a[0].turns[0].question_reader_trace==$b[0].question_reader_trace)' > equivalence.check
ids=$(jq -r '.turns[0].prompt_ids|join(",")' script.json)
if "$bin" --discrete "${fixed[1]}" --prompt-ids "$ids" --question-reader-cursor > unframed.out 2> unframed.err; then exit 1; fi
rg 'framed user message' unframed.err >/dev/null
for flag in base pair; do
  more=()
  if test "$flag" = pair; then more+=(--question-reader-pair-agreement); fi
  "$old/reader/build/target/release/uor-chat" "${args[@]}" "${more[@]}" --script two.json > "old-$flag.json"
  "$bin" "${args[@]}" "${more[@]}" --script two.json > "new-$flag.json"
  cmp "old-$flag.json" "new-$flag.json"
done
sha256sum *.json *.check *.out *.err > smoke.sha256
