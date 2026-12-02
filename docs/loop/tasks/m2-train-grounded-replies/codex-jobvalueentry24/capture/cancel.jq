def check($p; $r; $span):
    $r.prompt as $tape |
    ($r.home_period + 1) as $boundary |
    ($p.steps | map(.emitted)) as $tokens |
    $p.job_opener_receipt as $opener |
    $p.job_successor_receipt as $successor |
    $successor.connector_lookup as $connector |
    $p.steps[$boundary+2] as $is |
    $p.steps[$boundary+3] as $head |
    {
        id:$r.id, pending:$r.pending, terminal:$p.terminal,
        original_copies:(
            $tokens[:$boundary] == $r.expected[:$boundary] and
            all(range($boundary); . as $i | $r.copy[$i] == null or $p.steps[$i].source == $r.copy[$i]) and
            ([$p.steps[]|select(.release_armed)|.source][:2] == [$span.job[1],$span.home[1]]) and
            any($p.release_receipts[]; .pending == "home" and .status == "selected")
        ),
        original_spans:(
            $r.reached and $r.first_stop == "eos" and
            $span.job == [$r.sources.job.start,$r.sources.job.period] and
            $span.home == [$r.sources.home.start,$r.sources.home.period] and
            $r.user_ranges[1][0] <= $span.job[0] and $span.job[1] < $span.home[0] and
            $span.home[1] < $r.user_ranges[1][1] and
            $tape[$span.job[0]:$span.job[1]] == $r.sources.job.ids and
            $tape[$span.home[0]:$span.home[1]] == $r.sources.home.ids and
            $tape[$span.job[1]] == 16 and $tape[$span.home[1]] == 16 and
            $tape[$span.job[0]] == $tape[$span.home[0]] and
            $tape[$span.job[0]+1] != $tape[$span.home[0]+1]
        ),
        shared_head:$tape[$span.job[0]],
        observed_head:$head.emitted, head_source:$head.source,
        valid_boundary:(if $r.pending == "stop" then
            $tokens == $r.expected and $p.terminal == "eos" and
            $p.post_home_receipt.index == $boundary and
            $p.post_home_receipt.pending == "stop" and $p.post_home_receipt.status == "selected" and
            $p.post_home_receipt.donor_pair_key == 393486451 and $p.post_home_receipt.ladder_read.token == 1 and
            $opener == null and $successor == null
        else
            $p.post_home_receipt.pending == "job" and
            $opener.status == "selected" and $opener.index == $boundary and $opener.operator == "Entry::Next" and
            $opener.source == ($tape|length) and $p.steps[$boundary].emitted == 2997 and
            $p.steps[$boundary].source == $opener.source and
            $successor.status == "selected" and $successor.index == ($boundary+1) and $successor.operator == "Entry::Next" and
            $successor.source == ($opener.source+1) and $p.steps[$boundary+1].emitted == 1541 and
            $p.steps[$boundary+1].source == $successor.source and
            $connector.index == ($boundary+2) and $connector.incoming_cursor == $successor.source and
            $connector.native_next == null and $connector.ladder_winner.token == 435 and
            $connector.ladder_winner.source == null and $connector.emitted == 435 and
            $connector.source == null and $connector.outgoing_cursor == null and
            $is.raw == $connector.raw and $is.raw == $is.proposal_raw and $is.raw[0] == 2 and
            $is.emitted == 435 and $is.source == null and $is.active_after == null and
            $head.incoming_cursor == null and $head.emitted == $tape[$span.job[0]] and $head.source == null
        end)
    };

($references[0].rows | INDEX(.id)) as $refs |
($spans[0].rows | INDEX(.id)) as $intervals |
[$observed[0].rows[] |
    check(.passes[0]; $refs[.id]; $intervals[.id]) |
    .valid = (.original_copies and .original_spans and .valid_boundary)] as $rows |
if ($rows|length) == 64 and
   ([$rows[]|select(.pending == "stop")]|length) == 32 and
   ([$rows[]|select(.pending == "job")]|length) == 32 and all($rows[];.valid)
then {
    cases:($rows|length), original_copies:64, physical_span_pairs:64, exact_stop_eos:32,
    authenticated_repeat_prefix:32, source_less_native_connector:32, source_less_shared_head:32,
    observed_repeat_heads:([$rows[]|select(.pending == "job")|.observed_head]|unique),
    rows:$rows
}
else error("archived value-entry cancel probe failed for " + ([$rows[]|select(.valid|not)|.id]|join(",")))
end
