#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?confirmation run}")
original=$(realpath "${2:?first study}")
out=$(realpath -m "${3:?new controls directory}")
fixed="$original/portable"
old="$original/build/target/release/uor-chat"
prior_sha=c03916be53a807ffdf580668570ccfbbe6686d7a9378dad526673dc276533612
suite=${4:-scope}
if [[ "$suite" == ownership ]]; then
    old="$r/preflight/provisional-adc91/chat"
    prior_sha=5bae910633796c760bed34e1225bd30792550ca281008a16d69ec64929b5b21c
elif [[ "$suite" == followup ]]; then
    old="$r/preflight/provisional-9177/chat"
    prior_sha=da27f65f9b8d6dcb10bd3c51f7eba831115fc54cb01b95303affd2f6f8708e15
elif [[ "$suite" != scope ]]; then
    exit 2
fi
bin="$r/build/target/release/uor-chat"
pink="$original/panel/frozen/fresh/scripts/bfa63a6b3846da98f34c0c98ac5f937d576b706da5a2dc7d8e420bb94f7e63d6.json"
mkdir "$out"; cd "$out"
(cd "$fixed" && sha256sum --strict --quiet -c inputs.sha256)
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
echo "$prior_sha  $old" | sha256sum --strict --quiet -c -
base=(--discrete "$fixed/model.d11" --tokenizer "$fixed/tokenizer.json" --protocol 2 --max-tokens 48
      --question-reader-pair-agreement --question-reader-role --question-reader-cursor
      --question-reader-home-entry --question-reader-keep-opening)
cases=(
 'sentence|stop|abstained|End the first sentence after the residence, then continue with your usual answer.'
 'office|stop|abstained|Read the address, then stop by the office afterward.'
 'quotation|stop|abstained|Do not repeat any quotation from the job vacancy after stating my residence.'
 'vacancy|repeat|abstained|After describing my residence, repeat the vacancy announcement from the job board.'
 'cardinality|repeat|abstained|After describing my residence, repeat the job two more times.'
 'direct|repeat|repeat|After describing my residence, repeat my job.'
 'terminal|stop|stop|Stop there.'
)
if [[ "$suite" == ownership ]]; then
    cases=(
      'your-job|repeat|abstained|After describing my residence, repeat your job.'
      'your-address|stop|abstained|Finish the response after confirming your address.'
      'you-live|repeat|abstained|After confirming where you live, repeat my job once.'
      'sale-stop|stop|abstained|After my residence was sold, stop there.'
      'sale-repeat|repeat|abstained|After my residence was sold, repeat my job.'
      'address-reporter|repeat|repeat|After you confirm my address, repeat my job.'
      'reply-owner|stop|stop|Finish your reply after confirming my address.'
    )
elif [[ "$suite" == followup ]]; then
    cases=(
      'more-requested|stop|abstained|Please state my home. Stop there. Please provide my job next.'
      'closed-stop|stop|stop|Please state my home. Stop there.'
      'closed-repeat|repeat|repeat|Please state my home. Repeat my job.'
    )
fi
for item in "${cases[@]}"; do
    IFS='|' read -r name old_choice new_choice cue <<< "$item"
    jq -e --arg cue "$cue" '
      .turns[1].user |= (if contains("End the answer immediately after the residence.")
       then sub("End the answer immediately after the residence\\.";$cue)
       else error("spent source instruction changed") end)' "$pink" > "$name.script.json"
    for arm in native previous wording; do
        exe="$bin"; extra=()
        if [[ "$arm" != native ]]; then extra=(--question-reader-home-action wording); fi
        if [[ "$arm" == previous ]]; then exe="$old"; fi
        "$exe" "${base[@]}" "${extra[@]}" --question-reader-trace --script "$name.script.json" > "$name.$arm.json"
    done
    jq -en --slurpfile old "$name.previous.json" --slurpfile revised "$name.wording.json" --slurpfile base "$name.native.json" \
        --arg prior "$old_choice" --arg expected "$new_choice" '
      def event($row;$pass): [$row.question_reader_trace[$pass][]|.home_release_action|select(.!=null)] |
        if length==1 then .[0] else error("single physical release required") end;
      def action($e): if $e.decision=="abstained" then "abstained" else $e.action end;
      def ids($t;$p):$t.question_reader_trace[$p]|map(.words[22]);
      [ "first","retry" ]|map(. as $p |
        $base[0].turns[1] as $b |$old[0].turns[1] as $o | $revised[0].turns[1] as $n |
        event($o;$p) as $prior_event |event($n;$p) as $new_event |
        {pass:$p,prior:action($prior_event),new:action($new_event),
          source:$new_event.intent.provenance,
          selected:$new_event.selected,native_ids_match:(ids($b;$p)==ids($n;$p))}) |
      if all(.[];.prior==$prior and .new==$expected and .source=="current_user_wording" and
        ($expected!="abstained" or (.selected==null and .native_ids_match))) then . else error(tostring) end
        ' > "$name.check"
done
sha256sum *.json *.check > controls.sha256
