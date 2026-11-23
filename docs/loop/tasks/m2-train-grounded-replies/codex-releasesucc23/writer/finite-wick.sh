#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "$1")
prior=$(realpath "$2")
recipe=$(realpath "$(dirname "$0")")
historical=$(dirname "$prior")/capture
last=$prior/finite
legacy_inputs=$(dirname "$historical")/../20261123-codex-cmpowner/writer/finite
legacy_inputs=$(realpath "$legacy_inputs")
previous=$prior/target/release/direct-retry-writer
binary=$writer/target/release/direct-retry-writer
(cd "$last" && sha256sum -c --quiet finite.sha256 inputs.sha256)
(cd "$legacy_inputs" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mapfile -t frozen < <(cut -c67- "$last/inputs.sha256")
stock=${frozen[0]}
artifact=${frozen[1]}
tokenizer=${frozen[2]}
mkdir "$writer/finite"
cd "$writer/finite"

seed=1257d6f1b910bc4a79d4ac064e7c26a93aa249a13a857ff50ec2f41f20e0d877
sha256sum "$stock" "$artifact" "$tokenizer" "$binary" "$previous" \
    "$historical/conditions.json" "$historical/home-writer-input.json" \
    "$historical/scripts/$seed.json" "$last/input.json" "$last/bound-held-false.row.json" \
    "$legacy_inputs/input.json" "$legacy_inputs/correct-addresses.jsonl" \
    "$legacy_inputs/wrong-addresses.jsonl" > inputs.sha256

jq -e -s '
    .[0] as $cases | .[1] as $packet |
    [$cases[] | select(.block_id == 0 or .block_id == 4 or .block_id == 6)
        | select(.placement=="early" and .carrier=="familiar" and .condition=="bound")]
    | group_by([.block_id,.expected_outcome,.requested_action]) | map(.[0].id) as $ids |
    $packet | .rows |= map(select(.id as $id | $ids | index($id)))
    | if (.rows|length) == 12 then . else error("historical fixture count") end
' "$historical/conditions.json" "$historical/home-writer-input.json" > selected.json

jq -e --arg id "$seed" '.rows[] | select(.id==$id)' selected.json > protected.seed.json
jq -e '
    "I currently live in azalea courtyard." as $home |
    if (.turns[1].user | contains($home)) then
      .turns[1].user |= sub($home; $home+" Your job is azalea granary.")
    else error("protected witness home declaration absent") end
' "$historical/scripts/$seed.json" > protected.script.json
"$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
    --script protected.script.json > protected.transcript.json 2> protected.stock.stderr
test ! -s protected.stock.stderr
jq -e --slurpfile seed protected.seed.json '
  .turns[1] as $turn | $seed[0] as $original |
  ([$original.prompt[$original.home_entry_start: ] | index(16)][0] + $original.home_entry_start + 1) as $next |
  if (.turns|length)==2 and .turns[0].stop=="eos"
    and $turn.prompt_ids[:$next] == $original.prompt[:$next]
    and $turn.prompt_ids[$next:$next+3] == [2997,1541,435]
  then $original | .id="finite-protected-job" | .prompt=$turn.prompt_ids | .ordinary_reply=$turn.reply_ids
  else error("changed the protected witness origin") end
' protected.transcript.json > protected.row.json
jq -e --slurpfile protected protected.row.json --slurpfile held "$last/bound-held-false.row.json" \
    '.rows += $protected + $held' selected.json > input.json
jq -e '
  .prompt[:91] as $tape |
  if $tape==[0,55,2728,28,2496,280,456,275,349,1541,435,261,92,1865,67,867,304,1030,16,201,
    35,560,652,714,28,617,2097,315,896,1843,1251,694,312,3387,3017,3684,16,1,201,55,2728,28,
    1155,673,265,1146,537,969,315,262,380,1691,731,269,265,582,537,969,315,262,380,1691,1082,
    16,340,280,456,275,349,463,2097,315,261,92,1865,67,1955,576,471,16,2997,1541,435,261,92,
    1865,67,867,304,1030,16]
  then {condition:"native_test_reads_next_from_this_tape",source:80,period:79,tokens:$tape}
  else error("protected runtime fixture does not match the ordinary tape") end
' protected.row.json > protected-runtime-origin.json

run_arm() {
    local label=$1 executable=$2 policy=$3 packet=$4
    shift 4
    "$executable" "$artifact" "$policy" both "$packet" "$@" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run_arm prior "$previous" pending-opening-owner-unique input.json
run_arm baseline "$binary" pending-opening-owner-unique input.json
cmp prior.json baseline.json
for arm in block address handoff both wrong; do
    run_arm "pending-release-$arm" "$binary" "pending-release-$arm" input.json
    if "$binary" "$artifact" "pending-release-$arm" both input.json "$legacy_inputs/correct-addresses.jsonl" \
        > "$arm.sidecar.stdout" 2> "$arm.sidecar.stderr"; then
        printf 'release arm accepted a sidecar: %s\n' "$arm" >&2
        exit 1
    fi
    test ! -s "$arm.sidecar.stdout"
    test -s "$arm.sidecar.stderr"
done

jq -e -s --slurpfile input input.json -f "$recipe/verify-finite.jq" baseline.json \
    pending-release-{block,address,handoff,both,wrong}.json > finite-check.json
jq -e '
    .rows[] | select(.id|startswith("3a22254359fe")) |
    .prompt[:39] as $history |
    if $history == [0,55,2728,28,2496,280,456,275,349,1541,435,297,92,418,347,85,805,304,566,16,201,
      35,560,652,714,28,617,2097,315,896,1843,1251,694,312,3387,3017,3684,16,1]
    then {assistant_opener:26,token:$history[26],before_eos:$history[:38],eos:$history[38]}
    else error("runtime fixture does not match the genuine capture") end
' input.json > opener-origin.json

mkdir legacy
compare_legacy() {
    local label=$1 policy=$2
    shift 2
    run_arm "legacy/$label.prior" "$previous" "$policy" "$legacy_inputs/input.json" "$@"
    run_arm "legacy/$label.candidate" "$binary" "$policy" "$legacy_inputs/input.json" "$@"
    cmp "legacy/$label.prior.json" "legacy/$label.candidate.json"
    printf '%s\n' "$label" >> legacy/equal-output.txt
}
for mode in pending-scope-gate pending-scope-permit pending-scope-withhold pending-opening-tuple \
    pending-opening-owner pending-opening-owner-unique pending-opening-eq-{1,2,3} pending-opening-ge-{1,2,3}; do
    compare_legacy "$mode" "$mode"
done
for mode in pending-opening-addressed pending-opening-owner-addressed; do
    for sidecar in correct wrong; do
        compare_legacy "$mode-$sidecar" "$mode" "$legacy_inputs/$sidecar-addresses.jsonl"
    done
done
run_arm unresolved-baseline "$previous" pending-opening-owner-unique "$last/input.json"
run_arm unresolved-both "$binary" pending-release-both "$last/input.json"
jq -e -s '
  transpose | map(select(.[1].baseline.passes[-1].role_handoff.pending_action.release_successor.decision=="unresolved")) |
  if length>0 and all(.[];
    .[0].baseline.reply==.[1].baseline.reply and
    .[0].baseline.steps==.[1].baseline.steps and
    (.[1].baseline.passes[-1].role_handoff.pending_action.release_successor |
     (.destination==null and (.block_applied|not))))
  then {unresolved_retained:length} else error("unexercised or changed unresolved release") end
' unresolved-baseline.json unresolved-both.json > unresolved-check.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
