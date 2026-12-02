#!/usr/bin/env bash
# Cross-check the returned replay against the original ordinary records.
set -euo pipefail
bundle=$(realpath "${1:?original sealed Wick inputs}")
returned=$(realpath "${2:?Wick return with verified seal}")
(cd "$bundle"; sha256sum --strict --quiet -c input.sha256)
(cd "$returned"; sha256sum --strict --quiet -c results.sha256)
test -s "$returned/full/completed.utc"
codec=$(awk '$2=="tokenizer.json"{print $1}' "$bundle/input.sha256")
device=$(awk '$2=="window-device-int"{print $1}' "$bundle/input.sha256")
while IFS=$'\t' read -r cohort artifact capture expected _; do
    path="$returned/full/$cohort"
    wall_ns=$(awk -v cohort="$cohort" '$1==cohort{print $2}' "$returned/full/cohort-wall-ns.tsv")
    jq -es --arg cohort "$cohort" --arg artifact "$artifact" --arg capture "$capture" \
        --arg codec "$codec" --arg device "$device" --argjson expected "$expected" --argjson wall_ns "$wall_ns" \
        --slurpfile slots "$path/slot-parity.json" --slurpfile trace "$bundle/$cohort.jsonl" \
        --slurpfile detail "$path/replay-rows.json" '
        select(length==1)|.[0]
        | select(.artifact_sha256==$artifact and .trace_sha256==$capture and .tokenizer_sha256==$codec
            and .captured==$expected and (.reached_turns==([$trace[]|.record.turns|length]|add))
            and (.unreached_turns==([$trace[]|.record.requested_turns - (.record.turns|length)]|add))
            and (.reached_turns+.unreached_turns==([$trace[].record.requested_turns]|add))
            and all(.devices[]; .device_executable_sha256==$device)
            and ($slots|length)==1 and $slots[0].slot_and_distance_bit_exact and $slots[0].turns==.reached_turns
            and ($detail|length)==1 and ($detail[0]|length)==.reached_turns
            and ([$detail[0][].learned_steps]|add)==.learned_steps
            and ([$detail[0][]|select(.fallback)]|length)==.fallback_turns
            and ([$detail[0][]|select(.release_reached)]|length)==.release_reached)
        | {cohort:$cohort,captured,reached_turns,unreached_turns,learned_steps,fallback_turns,
           release_reached,wall_ns:$wall_ns,device_us:([.devices[].device_invocation_elapsed_us]|add),
           artifact_sha256,trace_sha256,tokenizer_sha256,device_executable_sha256:$device}' "$path/verify.json" |
        jq -c .
done < "$bundle/cohorts.tsv" | jq -es '
   def totals:
     {cohorts:length,captured:(map(.captured)|add),reached_turns:(map(.reached_turns)|add),
      unreached_turns:(map(.unreached_turns)|add),learned_steps:(map(.learned_steps)|add),
      fallback_turns:(map(.fallback_turns)|add),release_reached:(map(.release_reached)|add),
      wall_ns:(map(.wall_ns)|add),device_us:(map(.device_us)|add)};
   select(length==18 and (map(.cohort)|unique|length)==18 and (map(.captured)|add)==1056)
   | {total:totals,
      by_arm:(group_by(.cohort|split("-")[0])|map({key:(.[0].cohort|split("-")[0]),value:totals})|from_entries),
      cohorts:.}'
