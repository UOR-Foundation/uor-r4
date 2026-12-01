#!/usr/bin/env bash
# Verify finite grading using the pinned 4402 frozen capture and 4403 v2 truth.
set -euo pipefail
umask 077
if [[ $# != 4 ]]; then
  echo "usage: finite-grade.sh GRADER DATA_V2 UNIT_4402 NEW_OUTPUT" >&2
  exit 2
fi
grader=$1
data=$2
parent=$3
out=$4
projection=$parent/paired-panel/projection.json
capture=$parent/cold-evaluation-v4.2wBhieFu/captures/ordinary/frozen/capture.json
tokenizer=$parent/custody.CxCfQDOD/deps/tokenizer.json
tokenizer_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
mkdir "$out"
sha256sum "$grader" > "$out/grader.sha256"
sha256sum -c > "$out/inputs.log" <<PINS
e9e31fb4c76bb49d75cbf4eed1702053b147ca08ecd3afeb9dfedcb3e9a10d7e  $projection
20eb0a710f2d3d42ef2b37539108df9b3e9784ec9ac40d50df40617ab1ca1e98  $capture
$tokenizer_sha  $tokenizer
85f4b093efb8c6f4a16865288c33601932997304eb5d74ca69e07726b6938223  $data/manifest.json
PINS

# Observe genuine frozen stock rows. Construct learned receipts from the exact
# source addresses and answer IDs without invoking the model or the reader.
for cohort in fit development; do
  split=fit
  count=15
  if [[ $cohort == development ]]; then
    split=held
    count=12
  fi
  jq -n -c --arg split "$split" --arg tok_sha "$tokenizer_sha" \
    --slurpfile truth "$data/truth.jsonl" --slurpfile projection "$projection" \
    --slurpfile stock "$capture" --slurpfile tokenizer "$tokenizer" '
    def bounds: if . == null then null else [.start, .end] end;
    def byte_table:
      [range(256) | select((33 <= . and . <= 126 or 161 <= . and . <= 172 or 174 <= .) | not)]
      | to_entries | map({key: (.key + 256 | tostring), value: .value})
      | from_entries;
    def decode($vocab; $bytes):
      [.[] | $vocab[tostring] | explode[] | . as $code | $bytes[$code | tostring] // $code];
    def event($action; $token; $writer; $address; $start):
      {action: $action, emitted_id: $token, writer_id: $writer, address: $address,
       original_id: (if $address == null then null else $token end),
       cursor: (if $address == null then null else $address - $start + 1 end)};
    (byte_table) as $bytes
    | ($tokenizer[0].model.vocab | to_entries | map({key: (.value|tostring), value: .key})
       | from_entries) as $vocab
    | $truth[] | select(.cohort == $split) as $gold
    | ($projection[0].rows[] | select(.id == $gold.id) | .prefix) as $prefix
    | ($stock[0].rows[] | select(.id == $gold.id)) as $raw
    | {id: $gold.id, arm: "stock", response_bytes: $raw.response_bytes,
       trace: {prefix: $prefix, prefix_u16le_sha256: $raw.prefix_u16le_sha256,
               emitted: $raw.emitted, stop: $raw.stop, max_tokens: 32,
               checkpoint_sha256: $stock[0].checkpoint_sha256, tokenizer_sha256: $tok_sha,
               learned_source: null}} as $base
    | $base, (
      ("matched_eos", "exchanged_eos") as $arm
      |
          (if $arm == "matched_eos" then [$gold.original, $gold.aligned.absolute_tokens]
           else [$gold.exchanged, $gold.swapped.absolute_tokens] end) as [$target, $span]
          | $base | .arm = $arm
          | .trace.learned_source = {
            artifact_sha256: (if $arm == "matched_eos" then "a"*64 else "b"*64 end),
            training_sha256: "c"*64, source_range: ($gold.source_absolute|bounds),
            question_range: ($gold.question_absolute|bounds), events: []
          }
          | if $gold.paired_supervision then
              .response_bytes = ($target[:-1] | decode($vocab; $bytes))
              | .trace.emitted = $target | .trace.stop = "eos"
              | .trace.learned_source.events = [
                range($target|length) as $i
                | if $i == ($target|length)-1 then event("release_eos"; 1; 2; null; null)
                  else event((if $i == 0 then "enter" else "continue" end);
                             $target[$i]; 2; $span.start + $i; $gold.source_absolute.start)
                  end]
            else .trace.learned_source.events = [.trace.emitted[] | event("stock"; .; .; null; null)]
            end
      )
    ' > "$out/$cohort.jsonl"
  # The truth-derived fixture is deliberately limited to supervised pairs.
  "$grader" grade "$data" "$tokenizer" "$cohort" "$out/$cohort.jsonl" > "$out/$cohort.grade.json"
  jq -e --argjson count "$count" '
    .arms | (.stock.squad.pairs == 16 and .stock.squad.rows == 32)
    and (.matched_eos.squad | [.paired_own_source_wins, .paired_original_openings,
      .paired_original_exact_eos, .paired_partner_source_wins, .paired_exchanged_exact_eos]
      == [$count, $count, $count, 0, 0])
    and (.exchanged_eos.squad | [.paired_partner_source_wins, .paired_exchanged_openings,
      .paired_exchanged_exact_eos, .paired_own_source_wins, .paired_original_exact_eos]
      == [$count, $count, $count, 0, 0])
    and (all(.matched_eos, .exchanged_eos; .d87 |
      .rows == 32 and .false_source_enters == 0 and .stock_reply_changes == 0))
    and (all(.matched_eos.rows[] | select(.own_source);
      .first_original_error == null and .first_exchanged_error.offset == 0))
    and (all(.exchanged_eos.rows[] | select(.partner_source);
      .first_exchanged_error == null and .first_original_error.offset == 0))
  ' "$out/$cohort.grade.json" > "$out/$cohort.assert"
done

run_development() {
  "$grader" grade "$data" "$tokenizer" development "$out/$1.jsonl" \
    > "$out/$1.grade.json" 2> "$out/$1.stderr"
}

mutate() {
  jq -c "if .arm == \"matched_eos\" and .id == 64 then $2 else . end" \
    "$out/development.jsonl" > "$out/$1.jsonl"
}

assert_terminal() {
  jq -e --arg terminal "$2" --argjson expected "$3" --argjson actual "$4" --argjson offset "$5" '
    .arms.matched_eos | (.squad.paired_original_exact_eos == 11)
    and (.rows[] | select(.id == 64) |
      (.original_exact_eos == false and .terminal == $terminal
       and .first_original_error == {expected: $expected, actual: $actual, offset: $offset}))
  ' "$out/$1.grade.json" > "$out/$1.assert"
}

mutate cap '
  .trace.stop = "cap" | .trace.emitted[:-1] as $gold
  | if ($gold|length) != 8 then error("cap fixture needs eight lexical IDs") else . end
  | .trace.emitted = ($gold + $gold + $gold + $gold)
  | .response_bytes |= (. + . + . + .)
  | .trace.learned_source.events |= (.[:-1] + [
    range(8;32) as $i | $gold[$i % 8] as $token
    | {action: "stock", writer_id: $token, emitted_id: $token}])
'
run_development cap
opening=$(jq -r 'select(.arm == "matched_eos" and .id == 64) | .trace.emitted[0]' "$out/cap.jsonl")
assert_terminal cap wrong_or_missing_at_gold_eos 1 "$opening" 8

mutate bos '
  .trace.stop = "invalid_bos" | .trace.emitted[-1] = 0
  | .trace.learned_source.events[-1] = {action: "release", writer_id: 0, emitted_id: 0}
'
run_development bos
assert_terminal bos wrong_or_missing_at_gold_eos 1 0 8

mutate early_eos '
  .response_bytes |= .[:3] | .trace.emitted = [.trace.emitted[0], 1]
  | .trace.learned_source.events |= [.[0], .[-1]]
'
run_development early_eos
assert_terminal early_eos early_eos_after_correct_prefix 304 1 1

reject() {
  if run_development "$1"; then
    echo "grader unexpectedly accepted $1" >&2
    exit 1
  fi
  rg -F -- "$2" "$out/$1.stderr" > "$out/$1.assert"
}

mutate false_eos '.trace.stop = "eos" | .trace.emitted[-1] = 0'
reject false_eos "terminal token disagrees with stop"
mutate short_cap '.trace.stop = "cap" | .trace.emitted |= .[:-1]'
reject short_cap "terminal token disagrees with stop"
mutate wrong_bytes '.response_bytes[0] = 0'
reject wrong_bytes "response byte or special-token mismatch"
mutate wrong_source '.trace.learned_source.events[0].address = .trace.learned_source.question_range[0]'
reject wrong_source "emission does not bind to the original host source address"
mutate missing_row 'empty'
reject missing_row "capture arm denominator mismatch"

echo "PASS: fit and development reciprocal pairs, three terminal outcomes, five refusals"
