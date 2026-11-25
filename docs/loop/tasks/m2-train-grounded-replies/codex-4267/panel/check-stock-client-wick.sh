#!/usr/bin/env bash
set -euo pipefail

panel=$(realpath "${1:?sealed panel}")
client=$(realpath "${2:?new ordinary client}")
out=$(realpath -m "${3:?new diagnostic directory}")
runs=$(dirname "$(dirname "$(dirname "$panel")")")
archive="$runs/20261125-codex-repeated-value-release-archive/portable"
old="$archive/signed-stock"
model="$archive/model.d11"
tokenizer="$archive/tokenizer.json"
recipe="$panel/recipe"
case "$out" in "$(dirname "$panel")"/*) ;; *) exit 2 ;; esac
mkdir "$out"
cd "$out"
printf '%s  %s\n' \
    808e9d8a6e5427483ff6e7f7224fa83daab93fa2713ff0935616777694966f2d "$client" \
    1a73d3a2823f54161155514841b723d4544f272876d19e06a108024801b8dce9 "$old" \
    2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$model" \
    a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
    > identities.sha256
sha256sum --strict --quiet -c identities.sha256
sha256sum "$panel/freeze.sha256" "$0" >> identities.sha256

jq -e '.[0]|{id,user:.turns[0]}' "$panel/regress/reference.json" > old-fact-provenance.json
cp "$panel/train-v1/provenance/greeting.script.json" greeting.script.json
jq -n --slurpfile utterance old-fact-provenance.json '
  {schema:"uor-r4.chat-script/1",turns:[{user:"Hello."},{user:$utterance[0].user}]}' > fact-only.script.json

for variant in archived common; do
    bin="$old"
    if [[ $variant == common ]]; then bin="$client"; fi
    mkdir "$variant"
    bash "$recipe/capture-wick.sh" "$panel" regress "$bin" "$model" "$tokenizer" "$out/$variant/raw"
    bash "$recipe/grade-wick.sh" "$panel" regress "$out/$variant/raw" "$out/$variant/grade"
    for case_name in greeting fact-only; do
        args=(--discrete "$model" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48
            --script "$out/$case_name.script.json")
        "$bin" "${args[@]}" > "$variant/$case_name.plain.json" 2> "$variant/$case_name.plain.stderr"
        "$bin" "${args[@]}" --question-reader-trace > "$variant/$case_name.trace.json" 2> "$variant/$case_name.trace.stderr"
        cmp "$variant/$case_name.plain.stderr" "$variant/$case_name.trace.stderr"
        cmp <(jq -S . "$variant/$case_name.plain.json") \
            <(jq -S 'del(.turns[].question_reader_trace)' "$variant/$case_name.trace.json")
        jq -e -L "$recipe" --slurpfile script "$case_name.script.json" '
          include "raw";
          . as $run | ($run.turns[0].prompt_ids+$run.turns[0].reply_ids) as $history |
          require($run.requested_turns==($script[0].turns|length) and
            [$run.turns[].user]==[$script[0].turns[].user] and
            all($run.turns[];.role_action_trace==null) and
            ($run.requested_turns==1 or $run.turns[1].prompt_ids[:($history|length)]==$history);
            "historical diagnostic framing or genuine return is inconsistent") |
          [$run.turns[]|lanes(.)] as $lanes |
          require($run.completed_turns==([$lanes[]|select(.returned.stop=="eos")]|length);
            "historical diagnostic did not follow EOS") |
          [$lanes[]|{stop:.returned.stop,ids:.returned.ids,
            backed_candidate_reads:([.returned.read[]|select(.source!=null)]|length),retry:(.retry!=null)}]' \
            "$variant/$case_name.trace.json" > "$variant/$case_name.verified.json"
    done
done

for suffix in plain.json plain.stderr trace.json trace.stderr verified.json; do
    cmp "archived/greeting.$suffix" "common/greeting.$suffix"
    cmp "archived/fact-only.$suffix" "common/fact-only.$suffix"
done
cmp archived/greeting.plain.json "$panel/train-v1/provenance/greeting.json"
cmp archived/greeting.trace.json "$panel/train-v1/provenance/greeting.trace.json"
while IFS= read -r id; do
    for mode in plain trace; do
        for suffix in json stderr exit; do
            cmp "archived/raw/$mode/$id.$suffix" "common/raw/$mode/$id.$suffix"
        done
    done
done < "$panel/regress/runtime-ids.txt"
cmp archived/grade/rows.json common/grade/rows.json
cmp archived/grade/summary.json common/grade/summary.json

jq -en --slurpfile retention archived/grade/summary.json \
    --slurpfile greeting archived/greeting.verified.json \
    --slurpfile facts archived/fact-only.verified.json '
  {same_stdout_stderr_and_exit_for_all_retention_modes:true,same_genuine_greeting_and_trace:true,
   same_old_fact_payload_and_trace:true,validated_retention:$retention[0].overall.returned.issued,
   retention_exact:$retention[0].overall.returned.exact,retention_retries:$retention[0].overall.retries,
   genuine_greeting_backed_reads:$greeting[0][0].backed_candidate_reads,
   fact_only_completed:($facts[0]|length),fact_only_second_stop:$facts[0][1].stop,
   fact_only_second_backed_reads:$facts[0][1].backed_candidate_reads}' > summary.json
date -u +%FT%T.%NZ > complete.utc
find . -type f ! -name diagnostic.sha256 -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > diagnostic.sha256
sha256sum --strict --quiet -c diagnostic.sha256 identities.sha256
cat summary.json
sha256sum diagnostic.sha256
