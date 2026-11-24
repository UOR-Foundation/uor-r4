def before_entry($expected; $actual; $index):
    $actual.steps[:$index] == $expected.steps[:$index]
    and $actual.job_opener_receipt == $expected.job_opener_receipt
    and $actual.job_successor_receipt == $expected.job_successor_receipt
    and $actual.release_receipts == $expected.release_receipts
    and $actual.post_home_receipt == $expected.post_home_receipt;

def entry($pass; $span; $arm; $prompt; $index):
    $pass.job_value_entry_receipt as $receipt |
    $pass.steps[$index] as $step |
    $receipt.arm == $arm and $receipt.status == "selected"
    and $receipt.index == $index and $receipt.connector_index == ($index - 1)
    and $receipt.selected_span == $span and $receipt.lookup_cursor == ($span[0] - 1)
    and $receipt.incoming_cursor == null and $receipt.reason == null
    and $receipt.operator == "Entry::Next" and $receipt.entry == $step.raw[16:21]
    and $receipt.entry == [3,0,0,0,0]
    and $receipt.source == $span[0] and $step.source == $receipt.source
    and $receipt.token == $prompt[$span[0]] and $step.emitted == $receipt.token
    and $step.action == "job_value_entry" and $step.raw[0] == 13
    and $step.active_before == null and $step.active_after == $span[0]
    and $pass.steps[$index - 1].emitted == 435 and $pass.steps[$index - 1].source == null;

def movement($pass; $span; $prompt; $index):
    $pass.job_value_entry_receipt.lookups as $lookups |
    $lookups[0] as $entry |
    ($lookups | map(select(.release_armed)) | first) as $per |
    (($lookups | map(select(.index == ($per.index + 1))) | first) // null) as $after |
    {
        second: $pass.steps[$index + 1],
        release: $per,
        after: $after,
        terminal: $pass.terminal,
        physical_period: ($per.source == $span[1] and $per.emitted == 16),
        typed_trace: (
            $entry.operator == "Entry::Next"
            and $entry.raw == $pass.steps[$index].raw
            and all($lookups[] | select(.operator == "CursorTrace::select");
                .source == (.active_before + 1) and .emitted == $prompt[.source] and .action == "continue"
                and .incoming_cursor == .active_before
                and (.release_armed
                    | if . then $per.outgoing_cursor == $span[1] and $per.active_after == null
                      else true end))
            and ($after == null or (
                $after.incoming_cursor == $span[1] and $after.decision.release_pending
                and ($after.decision.release_consumed | not)
                and $after.operator == null
                and (($after.terminal == "exhausted" and $after.emitted == null)
                    or ($after.raw == $after.proposal_raw and $after.emitted != null))))
        )
    };

($blind[0].rows | INDEX(.id)) as $prompts |
($spans[0].rows | INDEX(.id)) as $bounds |
($native[0].rows | INDEX(.id)) as $natives |
($correct[0].rows | INDEX(.id)) as $jobs |
($wrong[0].rows | INDEX(.id)) as $homes |
[
    $baseline[0].rows[] |
    . as $baseline |
    .id as $id |
    $baseline.passes[0] as $prior |
    select($prior.post_home_receipt.pending == "job") |
    $prompts[$id].prompt as $prompt |
    $bounds[$id] as $span |
    $natives[$id].passes[0] as $native |
    $jobs[$id].passes[0] as $job |
    $homes[$id].passes[0] as $home |
    ($prior.job_successor_receipt.connector_lookup.index + 1) as $index |
    movement($job; $span.job; $prompt; $index) as $job_result |
    movement($home; $span.home; $prompt; $index) as $home_result |
    {
        id: $id,
        index: $index,
        job: $job_result,
        home: $home_result,
        shared_first: ($prompt[$span.job[0]] == $prompt[$span.home[0]]),
        distinct_second: ($prompt[$span.job[0] + 1] != $prompt[$span.home[0] + 1]),
        prefix: (before_entry($prior; $job; $index) and before_entry($prior; $home; $index)),
        native: (
            $native.job_value_entry_receipt.status == "native"
            and ($native.job_value_entry_receipt.lookups | length) == 1
            and $native.job_value_entry_receipt.lookups[0].outgoing_cursor == $native.steps[$index].source
        ),
        linked: (entry($job; $span.job; "job"; $prompt; $index)
            and entry($home; $span.home; "home"; $prompt; $index))
    }
] |
if length == 32 and all(.[]; .shared_first and .distinct_second and .prefix and .native and .linked and .job.typed_trace and .home.typed_trace)
    and any(.[]; .job.physical_period and .home.physical_period and .job.after != null and .home.after != null
        and .job.second.action == "continue" and .home.second.action == "continue"
        and .job.second.emitted != .home.second.emitted)
then .
else error("archived value path, same-color control or native prefix mismatch")
end
