#!/usr/bin/env bash
set -euo pipefail
cd -- "${1:?sealed dataset directory}"
sha256sum --strict --status -c members.sha256
(cd cases && sha256sum --strict --status -c members.sha256)
jq -e '.selected_train_reserve_pairs == [24,12] and .exact_question_length_pairs == 36 and
    .exact_release_length_pairs_train_reserve == [24,12] and .genuine_history_rows == 72 and
    .distinct_source_components_records_turns_and_target_families == 72 and .model_executions == 0'     gate.json >/dev/null
jq -se --slurpfile device cases/pairs.jsonl '
    def clean: ascii_downcase | [scan("[[:alnum:]]+")] | join(" ");
    length == 72 and ($device|length) == 36 and (map(.id) == [range(1;73)]) and
    (map(.source_component)|unique|length) == 72 and
    (map(.original_dialogue_id)|unique|length) == 72 and
    (map(.original_turn_id)|unique|length) == 72 and
    (map(.instruction|clean)|unique|length) == 72 and
    (map(.first_span|clean)|unique|length) == 72 and
    (map(.expected_reply|clean)|unique|length) == 72 and
    all(.[]; . as $r |
        .route == "direct" and .original_turn_one_based >= 2 and
        (.messages|length) == (2*.original_turn_one_based-1) and
        .messages[-1].content == .instruction and
        .claim.authority == .claim.claim and .raw_bytes == .claim.authority.raw_bytes and
        .source_successor_index == .source_range[1] and
        .prompt_ids[.source_range[0]:.source_range[1]] == .emitted_ids and
        .prompt_ids[.source_successor_index] == .source_successor_id and .source_successor_id > 1 and
        .expected_ids[:(.emitted_ids|length)] == .emitted_ids and
        .expected_ids[(.emitted_ids|length)] == .expected_release_id and .expected_ids[-1] == 1 and
        (if .condition == "stop" then .expected_release_id == 1 else
            .condition == "continue" and .expected_release_id == .source_successor_id end) and
        (if .wrong_occurrence == null then true else
            .wrong_occurrence as $decoy |
            ($decoy.absolute_index < .source_range[0] or $decoy.absolute_index > .source_range[1]) and
            .prompt_ids[$decoy.absolute_index] == $decoy.token_id and $decoy.token_id == .source_successor_id end) and
        ($device[.pair-1] | .pair_id == $r.pair and
            ((if $r.condition == "stop" then .a else .b end) |
                .prefix == ($r.prompt_ids + $r.emitted_ids) and
                .expected == $r.expected_ids[($r.emitted_ids|length):]))) and
    (group_by(.pair) | length == 36 and all(.[]; length == 2 and
        .[0].condition == "stop" and .[1].condition == "continue" and
        .[0].question_ids == .[1].question_ids and
        (.[0].emitted_ids|length) == (.[1].emitted_ids|length) and
        .[0].split == .[1].split and
        .[0].split == (if .[0].pair <= 24 then "train" else "reserved_from_public_train" end)))
' cases/cases.jsonl >/dev/null
hash() { sha256sum | cut -d ' ' -f 1; }
successor_pin() { printf 'uor-r4.v3-release-successor/1\n%s\n%s\n' "$1" "$2" | hash; }
while IFS= read -r row; do
    IFS=$'\t' read -r id message_sha prefix_sha first_sha start end claim_pin source_index source_pin wrong_index wrong_pin < <(
        jq -r '[.id,.messages_sha256,.claim.authority.prefix_sha256,.claim.authority.first_user_sha256,
            .raw_bytes[],.claim_pin,.source_successor_index,.source_successor_pin,
            (.wrong_occurrence.absolute_index // "-"),(.wrong_occurrence.pin // "-")] | @tsv' <<<"$row"
    )
    printf -v dir 'cases/%04d' "$id"
    [[ "$(hash < "$dir/messages.json")" == "$message_sha" ]]
    [[ "$(jq -rj '.[0].content' "$dir/messages.json" | hash)" == "$first_sha" ]]
    [[ "$(jq -rj '.[0].content' "$dir/messages.json" |
          dd bs=1 skip="$start" count="$((end-start))" status=none | hash)" == \
       "$(jq -rj '.first_span' <<<"$row" | hash)" ]]
    [[ "$(jq -r '.prompt_ids | @tsv' <<<"$row" |
          perl -ane 'print pack("v*", @F)' | hash)" == "$prefix_sha" ]]
    [[ "$(jq -c '.claim' <<<"$row")" == "$(jq -c '.' "$dir/true.json")" ]]
    [[ "$(printf 'uor-r4.v3-source-authority/1\n%s\n%s\n%s\n%s\n' "$prefix_sha" "$first_sha" "$start" "$end" | hash)" == "$claim_pin" ]]
    [[ "$(successor_pin "$prefix_sha" "$source_index")" == "$source_pin" ]]
    if [[ "$wrong_index" == "-" ]]; then
        [[ ! -e "$dir/wrong-successor.json" ]]
    else
        [[ "$(jq -c '.wrong_occurrence' <<<"$row")" == "$(jq -c '.' "$dir/wrong-successor.json")" ]]
        [[ "$(successor_pin "$prefix_sha" "$wrong_index")" == "$wrong_pin" ]]
    fi
done < cases/cases.jsonl
echo 'PASS 72 authenticated dataset rows'
