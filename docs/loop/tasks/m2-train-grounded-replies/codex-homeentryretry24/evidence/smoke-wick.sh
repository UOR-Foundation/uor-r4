#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
out=$(realpath -m "${2:?new preflight directory}")
previous=$(dirname "$r")/20261124-codex-rolecursor
held="$previous/panel/frozen/long"
portable="$previous-archive/restore-check/portable"
old="$previous/build/target/release/uor-chat"
bin="$r/build/target/release/uor-chat"
mkdir "$out"; cd "$out"
echo "8be721e21bcf5b1bc353d26c8d9394d0937d675093c929a1036846673eeff60e  $old" | sha256sum --strict --quiet -c -
(cd "$portable" && sha256sum --strict --quiet -c inputs.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
id=db54e9f78608b27f4fffb3277b8c335b0e1b97aff74c5cfd47fdc9c2feae9108
args=(--discrete "$portable/model.d11" --tokenizer "$portable/tokenizer.json" --protocol 2 --max-tokens 48)
base=(--question-reader-pair-agreement --question-reader-role --question-reader-cursor)
script="$held/scripts/$id.json"
for legacy in saved combined; do
    args_legacy=()
    if [[ $legacy == combined ]]; then args_legacy=("${base[@]}"); fi
    "$old" "${args[@]}" "${args_legacy[@]}" --script "$script" --question-reader-trace > "old-$legacy.json"
    "$bin" "${args[@]}" "${args_legacy[@]}" --script "$script" --question-reader-trace > "new-$legacy.json"
    cmp "old-$legacy.json" "new-$legacy.json"
done
for arm in entry opener both wrong_entry wrong_opener; do
    case "$arm" in
        entry) extra=(--question-reader-home-entry) ;;
        opener) extra=(--question-reader-keep-opening) ;;
        both) extra=(--question-reader-home-entry --question-reader-keep-opening) ;;
        wrong_entry) extra=(--question-reader-home-rival) ;;
        wrong_opener) extra=(--question-reader-home-rival --question-reader-keep-opening) ;;
    esac
    "$bin" "${args[@]}" "${base[@]}" "${extra[@]}" --script "$script" --question-reader-trace > "$arm.json"
    "$bin" "${args[@]}" "${base[@]}" "${extra[@]}" --script "$script" > "$arm.plain.json"
    jq -Se 'del(.turns[].question_reader_trace)' "$arm.json" | cmp - <(jq -Se . "$arm.plain.json")
done
"$bin" "${args[@]}" --question-reader-keep-opening --question-reader-home-entry "${base[@]}" --script "$script" --question-reader-trace | cmp - both.json
jq '.turns=[.turns[1]]' "$script" > one.json
message=$(jq -r '.turns[0].user' one.json)
"$bin" "${args[@]}" --say "$message" --question-reader-home-entry --question-reader-keep-opening --question-reader-trace > one-say.json
"$bin" "${args[@]}" --script one.json "${base[@]}" --question-reader-home-entry --question-reader-keep-opening --question-reader-trace > one-script.json
jq -en --slurpfile s one-say.json --slurpfile t one-script.json '
  $s[0].generated_ids==$t[0].turns[0].reply_ids and
  $s[0].question_reader_trace==$t[0].turns[0].question_reader_trace' > single-script.check
if "$bin" "${args[@]}" --script "$script" --question-reader-home-entry --question-reader-home-rival > bad.out 2> bad.err; then exit 1; fi
rg -q 'choose one' bad.err
if "$bin" --discrete "$portable/model.d11" --prompt-ids 0,1 --question-reader-keep-opening > ids.out 2> ids.err; then exit 1; fi
rg -q 'framed user message' ids.err
# The original older case pins the named read, proposed address, and three
# opener reads independently of any event names introduced in the new code.
jq -en --slurpfile b new-combined.json --slurpfile a entry.json --slurpfile o opener.json \
   --slurpfile ao both.json --slurpfile w wrong_entry.json --slurpfile wo wrong_opener.json '
  def t($x): $x[0].turns[1].question_reader_trace;
  def named($v): [$v.words[22],$v.words[21]];
  def opening($x): [$x[9:12][]|named(.)];
  t($b) as $old | opening($old.first) as $first |
  {different_sources_same_id:($b[0].turns[1].prompt_ids as $t|$t[37]==$t[51] and $t[38]!=$t[52]),
   old_first: (named($old.first[12])==[896,16] and $old.first[12].ladder.copy=={token:2102,source:51}),
   old_retry:(named($old.retry[9])==[2102,37]),original_opening:($first==[[617,13],[2097,14],[315,15]]),
   verified_first_entries:([t($a),t($ao)]|all(.[];named(.first[12])==[2102,51])),
   retained_retry_openings:([t($o),t($ao),t($wo)]|all(.[];opening(.retry)==$first)),
    injected_before_verification:([t($w),t($wo)]|all(.[];.first[12].home_entry as $e |
       $e.candidate.source==51 and $e.proposed.source==37 and $e.proposed.token==$e.candidate.token and
       $e.expected==51 and $e.rival.successor_source==38 and $e.decision=="refused")),
   refused_wrong_first:([t($w),t($wo)]|all(.[];named(.first[12])==named($old.first[12]))),
   combined_retry_entry:(named(t($ao).retry[12])==[2102,51])} |
   if all(.[];.==true) then . else error(tostring) end' > archived-positive.check
sha256sum *.json *.check *.out *.err > smoke.sha256
