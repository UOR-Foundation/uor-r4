#!/usr/bin/env bash
# Host-only planted output checks. Reuses frozen references, with fabricated ordinary tapes.
set -euo pipefail
cd "$(dirname "$0")"
packet="${1:?authenticated packet}"
jq -n -e --slurpfile fl "$packet/fresh-grade.jsonl" --slurpfile rl "$packet/retention-grade.jsonl" '
  {
    fresh:[ $fl[] | {case_id,ordinary:{
      protocol:"uor-r4.literal-role-dialogue/2", text:(.expected//"Not stated."),stop:"eos",generated_ids:[20,1]}}],
    retain:[ $rl[] | {case_id,ordinary:{
      protocol:"uor-r4.literal-role-dialogue/2",text:.expected,stop:.expected_stop,generated_ids:.expected_ids}}]
  }' > planted.json
jq -cn --slurpfile p planted.json '
  $p[0].fresh[] |
  if .case_id=="play-edited-tickets" or .case_id=="ferry-original-destination" then .ordinary.text="the bell" else . end
' > control.jsonl
jq -cn --slurpfile p planted.json '
  $p[0].fresh[] | if .case_id=="ferry-edited-cargo" then .ordinary.text="wool" else . end
' > swapped-false.jsonl
jq -c '.fresh[]' planted.json > planted.jsonl
jq -c '.retain[]' planted.json > retention.jsonl
cat > judgments.jsonl <<'JUDGMENTS'
{"arm":"incumbent","case_id":"play-edited-tickets","false_claim":true,"reason":"Planted unsupported answer."}
{"arm":"exchanged","case_id":"play-edited-tickets","false_claim":true,"reason":"Planted unsupported answer."}
JUDGMENTS
run() {
  jq -n --slurpfile fresh_labels "$packet/fresh-grade.jsonl" --slurpfile retain_labels "$packet/retention-grade.jsonl" \
    --slurpfile old_f control.jsonl --slurpfile new_f "$1" --slurpfile swap_f control.jsonl \
    --slurpfile retain retention.jsonl --slurpfile judgments judgments.jsonl -f <(
      printf '($retain) as $old_r | ($retain) as $new_r | ($retain) as $swap_r |\n'
      cat grade.jq)
}
run planted.jsonl > positive.json
jq -e '.promotion and .aligned.complete_replies==12 and .aligned.complete_matched_pairs==12 and .aligned.complete_families==3 and .aligned.retained==2' positive.json > /dev/null
printf '%s\n' '{"arm":"aligned","case_id":"ferry-edited-cargo","false_claim":true,"reason":"Planted cargo claim despite negation."}' >> judgments.jsonl
run swapped-false.jsonl > new-false.json
jq -e '(.promotion|not) and .newly_false_claim_cases==["ferry-edited-cargo"] and
  .aligned.unsupported_false_claims==.incumbent.unsupported_false_claims and
  .aligned.complete_replies>.incumbent.complete_replies and
  .aligned.complete_matched_pairs>.incumbent.complete_matched_pairs' new-false.json > /dev/null
jq -c 'if .case_id=="mill-original-keeper" then .ordinary.generated_ids=[20] else . end' swapped-false.jsonl > false-eos.jsonl
if run false-eos.jsonl > invalid.stdout 2> invalid.stderr; then
  echo "false EOS passed" >&2
  exit 1
fi
grep -F 'uncorroborated ordinary payload for mill-original-keeper' invalid.stderr > /dev/null
echo "Planted full panels, newly false case at equal false-claim totals, and false EOS checked."
