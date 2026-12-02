def first_error($actual; $expected):
    first(range(0; ([($actual|length), ($expected|length)]|max)) as $i
        | select($actual[$i] != $expected[$i])
        | {offset: $i, wanted: $expected[$i], emitted: $actual[$i]}) // null;

def step_at($attempt; $prompt; $offset):
    if $attempt[$offset] == null then null
    else
        $attempt[$offset] as $step
        | $step.words as $w
        | {
            words: $w,
            emitted: $w[22],
            kind: $w[0],
            form: $w[2],
            retry: ($w[3] == 1),
            cursor: (if $w[14] == 4294967295 then null else $w[14] end),
            source: (if $w[21] == 4294967295 then null else $w[21] end),
            role_source_token: (if $w[21] < ($prompt|length) then $prompt[$w[21]] else null end),
            before: $step.held_before_agreement,
            agreement: ($step.agreement // false),
            ladder: $step.ladder
        }
    end;

def view($record; $expected; $site):
    $record.turns[1] as $turn
    | $turn.question_reader_trace as $trace
    | {
        first_error: first_error(($trace.first // [] | map(.words[22])); $expected),
        returned_error: first_error(($turn.reply_ids // []); $expected),
        first_site: step_at($trace.first; $turn.prompt_ids; $site),
        returned_site: step_at(($trace.retry // $trace.first); $turn.prompt_ids; $site),
        retried: ($trace.retry != null),
        stop: $turn.stop,
        exact: ($turn.stop == "eos" and $turn.reply_ids == $expected),
        first_turn: $record.turns[0].reply_ids,
        expected_prefix_until_site: ($expected[:$site] == $turn.reply_ids[:$site])
    };

($baseline | INDEX(.row_id)) as $stock |
($candidate | INDEX(.row_id)) as $changed |
[$reference[0].rows[] | . as $row
 | ($stock[$row.id]) as $base
 | ($changed[$row.id]) as $intervention
 | view($base; $row.expected_full; 2) as $before
 | view($intervention; $row.expected_full; 2) as $after
 | {
    id: $row.id, earlier_statement_connector: ($row.expected_full_sources[3] - 1),
    expected: $row.expected_full[2],
    stock: $before, candidate: $after,
    stock_matches_capture: ($base.turns[1].reply_ids == $row.stock_reply),
    same_first_turn: ($before.first_turn == $after.first_turn),
    same_second_prompt: ($base.turns[1].prompt_ids == $intervention.turns[1].prompt_ids)
 }] as $rows |
{
    count: ($rows|length),
    stock_matches_capture: ([$rows[]|select(.stock_matches_capture)]|length),
    same_first_turn: ([$rows[]|select(.same_first_turn)]|length),
    same_second_prompt: ([$rows[]|select(.same_second_prompt)]|length),
    stock_first_site_correct: ([$rows[]|select(.stock.first_site.emitted == .expected)]|length),
    stock_returned_site_correct: ([$rows[]|select(.stock.returned_site.emitted == .expected)]|length),
    stock_returned_site_tokens: ([$rows[].stock.returned_site.emitted]|group_by(.)|map({token:.[0],count:length})),
    stock_returned_site_forms: ([$rows[].stock.returned_site.form]|unique),
    stock_returned_site_entries: ([$rows[].stock.returned_site.before.entry]|unique),
    stock_returned_site_retries: ([$rows[]|select(.stock.retried)]|length),
    candidate_first_site_correct: ([$rows[]|select(.candidate.first_site.emitted == .expected)]|length),
    candidate_returned_site_correct: ([$rows[]|select(.candidate.returned_site.emitted == .expected)]|length),
    candidate_returns_earlier_statement: ([$rows[]|select(.candidate.returned_site.source == .earlier_statement_connector and .candidate.returned_site.role_source_token == .expected)]|length),
    candidate_returned_first_errors: ([$rows[].candidate.returned_error.offset] | group_by(.)|map({offset:.[0],count:length})),
    candidate_retried: ([$rows[]|select(.candidate.retried)]|length),
    stock_exact: ([$rows[]|select(.stock.exact)]|length),
    candidate_exact: ([$rows[]|select(.candidate.exact)]|length),
    stock_stop: ([$rows[].stock.stop]|group_by(.)|map({stop:.[0],count:length})),
    candidate_stop: ([$rows[].candidate.stop]|group_by(.)|map({stop:.[0],count:length})),
    rows: $rows
}
