def source_token($p; $steps; $i):
    if $i < ($p|length) then $p[$i] else $steps[$i - ($p|length)].emitted end;

def arms($blind; $spans; $rivals; $baseline; $zero; $auth; $wrong):
    [$auth.rows[] | . as $a | $blind[.id].prompt as $p | $spans[.id] as $s |
        $rivals[.id].decoy_opener_index as $wrong_source |
        $zero[.id] as $n | $wrong[.id] as $w | $baseline[.id] as $b |
        range(0; (.passes|length)) as $pass |
        $a.passes[$pass] as $ap | $w.passes[$pass] as $wp | $n.passes[$pass] as $np |
        select($ap.job_opener_receipt != null) |
        $ap.job_opener_receipt as $ar | $wp.job_opener_receipt as $wr | $np.job_opener_receipt as $nr |
        $ar.index as $i | $ar.authenticated_source as $auth_source |
        $ap.steps[$i] as $as | $wp.steps[$i] as $ws |
        ($ap.steps[$i+1] // $ap.exhaustion) as $an |
        ($wp.steps[$i+1] // $wp.exhaustion) as $wn |
        {
            id: $a.id, pass: $pass, index: $i, auth_source: $auth_source, wrong_source: $wrong_source,
            native_selected: $np.steps[$i].emitted,
            selected_auth_terminal: $ap.terminal,
            selected_wrong_terminal: $wp.terminal,
            returned_native_terminal: $n.terminal,
            returned_auth_terminal: $a.terminal,
            returned_wrong_terminal: $w.terminal,
            authenticated_next: ($an|{emitted,source,form,action}),
            wrong_next: ($wn|{emitted,source,form,action}),
            good: (
                $nr.status == "native" and $ar.status == "selected" and $wr.status == "selected"
                and $i == $wr.index and $i == $nr.index
                and $ap.post_home_receipt.period_source == $s.home[1]
                and $ap.steps[$i-1].source == $s.home[1] and $ap.steps[$i-1].emitted == 16
                and $ap.steps[0].form == 1223 and $ar.original_assistant_opener_form == 1223
                and $ar.read_ceiling == $wr.read_ceiling
                and $ar.read_ceiling == ($auth_source + $ap.post_home_receipt.first_release_index)
                and $ap.steps[:$i] == $b.passes[$pass].steps[:$i]
                and $wp.steps[:$i] == $ap.steps[:$i]
                and $as.proposal_raw == $b.passes[$pass].steps[$i].proposal_raw
                and $ws.proposal_raw == $as.proposal_raw
                and [$ar.form,$as.form,$wr.form,$ws.form] == [1223,1223,1223,1223]
                and $auth_source == ($p|length) and $auth_source != $wrong_source
                and $as.action == "job_opener_next" and $ws.action == $as.action
                and $as.source == $auth_source and $ar.source == $as.source
                and $ws.source == $wrong_source and $wr.source == $ws.source
                and $as.raw[0] == 11 and $ws.raw[0] == 11
                and $as.raw[16:21] == [3,0,0,0,0] and $ws.raw[16:21] == $as.raw[16:21]
                and [$as.emitted,$ws.emitted] == [2997,2997]
                and source_token($p; $ap.steps; $auth_source) == 2997
                and source_token($p; $wp.steps; $wrong_source) == 2997
                and [$ar.source_successor_token,$wr.source_successor_token] == [1541,1589]
                and source_token($p; $ap.steps; $auth_source+1) == 1541
                and source_token($p; $wp.steps; $wrong_source+1) == 1589
                and $an.incoming_cursor == $auth_source and $an.lookup_cursor == $auth_source
                and $wn.incoming_cursor == $wrong_source and $wn.lookup_cursor == $wrong_source
                and $an.index == ($i+1) and $wn.index == ($i+1)
                and ($ap.steps | map(select(.action == "job_opener_next")) | length) == 1
                and ($wp.steps | map(select(.action == "job_opener_next")) | length) == 1
            )
        }];

arms(
    ($blind[0].rows | INDEX(.id));
    ($spans[0].rows | INDEX(.id));
    ($rival[0].rows | INDEX(.id));
    ($baseline[0].rows | INDEX(.id));
    ($native[0].rows | INDEX(.id));
    $authenticated[0];
    ($wrong[0].rows | INDEX(.id))
) as $reads |
if ($reads | length) == 32 and all($reads[]; .good) then
    {
        boundaries: ($reads|length),
        original_successor_on_tape: 1541,
        wrong_successor_on_tape: 1589,
        native_openers: ($reads|group_by(.native_selected)|map([.[0].native_selected,length])),
        authenticated_native_successors: ($reads|group_by(.authenticated_next)|map([.[0].authenticated_next,length])),
        wrong_native_successors: ($reads|group_by(.wrong_next)|map([.[0].wrong_next,length])),
        terminals: {
            selected_auth: ($reads|group_by(.selected_auth_terminal)|map([.[0].selected_auth_terminal,length])),
            selected_wrong: ($reads|group_by(.selected_wrong_terminal)|map([.[0].selected_wrong_terminal,length])),
            returned_native: ($reads|group_by(.returned_native_terminal)|map([.[0].returned_native_terminal,length])),
            returned_auth: ($reads|group_by(.returned_auth_terminal)|map([.[0].returned_auth_terminal,length])),
            returned_wrong: ($reads|group_by(.returned_wrong_terminal)|map([.[0].returned_wrong_terminal,length]))
        },
        cases: $reads
    }
else error("failed finite opener source or raw-prefix check") end
