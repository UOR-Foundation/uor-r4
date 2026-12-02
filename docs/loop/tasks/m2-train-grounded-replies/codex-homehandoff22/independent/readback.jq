def index_rows($rows): INDEX($rows[]; .id);
def status_counts: group_by(.) | map({value:.[0], count:length});
def require($condition; $message): if $condition then . else error($message) end;
def difference($a;$b):
  first(range(0; ([($a|length),($b|length)]|max)) | select($a[.] != $b[.])) // null;
index_rows($ref[0]) as $gold |
index_rows($rivals[0]) as $sources |
index_rows($input[0].rows) as $input_rows |
index_rows($prior[0]) as $previous |
index_rows($base[0]) as $baseline |
index_rows($wrong[0]) as $control |
require(length == 128 and ($gold|length)==128 and ($sources|length)==128; "row census") |
[.[] | . as $row | .id as $id |
 $gold[$id] as $g | $sources[$id] as $source | $input_rows[$id].prompt as $prompt |
 $row.baseline as $rb | $baseline[$id].baseline as $b | $control[$id].baseline as $w |
 $previous[$id].baseline as $p |
 require($prompt == .prompt and .prompt == $baseline[$id].prompt and .prompt == $control[$id].prompt and .prompt == $previous[$id].prompt; "prompt drift " + $id) |
 require(($b|del(.passes[].home_handoff))==$p and ($w|del(.passes[].home_handoff))==$p; "invalid parity " + $id) |
 require($rb.reply == $rb.passes[-1].reply and $rb.steps == $rb.passes[-1].steps and
         $rb.empty_read_retry == $b.empty_read_retry and ($rb.passes|length)==($b.passes|length); "retry drift " + $id) |
 {id:$id,intent:$g.intent,pair:$g.pair,
  passes:[range(0; $rb.passes|length) as $i |
    $rb.passes[$i] as $pass | $b.passes[$i] as $bp | $w.passes[$i] as $wp |
    $pass.home_handoff as $h | $h.event as $e | $bp.home_handoff.event as $be | $wp.home_handoff.event as $we |
    $source.home_source_start as $s | $source.home_source_period as $end |
    require($h.expected_source==$s and $h.rival_source==$source.selected_control.address and
       $prompt[$s]==$source.shared_first_token_id and $prompt[$h.rival_source]==$prompt[$s] and $h.rival_source!=$s;
       "distinct same-ID source mismatch "+$id) |
    require([$pass.discarded,$pass.empty_read,$pass.retry_policy,$pass.assistant_next]==
       [$bp.discarded,$bp.empty_read,$bp.retry_policy,$bp.assistant_next];"pass or Next drift "+$id) |
    if $e.status=="latched" then
      require($be.status=="baseline" and $we.status=="wrong_address" and
        $e.winning_copy_source==$s and $be.winning_copy_source==$s and $we.winning_copy_source==$s and
        $e.comparison_source==$s and $e.realized_source==$s and
        $we.comparison_source==$h.rival_source and $we.realized_source==null and $be.realized_source==null and
        ($e.ladder_winner=="copy_without_row" or $e.ladder_winner=="copy_over_row") and
        $pass.steps[$e.index].fallback and $pass.steps[$e.index].source==$s and
        $pass.steps[$e.index].proposal_raw==$bp.steps[$e.index].proposal_raw and
        $pass.steps[:$e.index]==$bp.steps[:$e.index] and $pass.reply[:$e.index+1]==$bp.reply[:$e.index+1];
        "copy ownership or prefix mismatch "+$id) |
      require(($pass.home_span.events | map(.actual_source))==[range($s;$end+1)] and
        ($pass.home_span.events | map(.actual_token))==$prompt[$s:$end+1] and
        ($pass.home_span.events | map(.copy_action))==["entry"]+[range($s;$end)|"native_next"] and
        all($pass.home_span.events[]; .index==($e.index+.actual_source-$s) and .actual_source==.expected_source and .actual_token==.expected_token) and
        $h.period==$pass.steps[$e.index+$end-$s] and $h.period.source==$end and $h.period.emitted==16;
        "incomplete sourced span "+$id) |
      require($h.release.index==$h.period.index+1 and $h.release.incoming_cursor==$end and $h.release.lookup_cursor==$end and
        ($h.release.step // $h.release.exhaustion)!=null and
        ($h.release.step==null or $h.release.step==$pass.steps[$h.release.index]);
        "release mismatch "+$id)
    else require(($pass|del(.home_handoff))==($bp|del(.home_handoff)) and $we.status!="wrong_address";
       "unexpected nontrigger drift "+$id) end |
    difference($pass.reply;$g.gold) as $offset |
    $pass.steps[$offset // 999] as $miss |
    require($e.status!="latched" or ($offset==$h.release.index+1 and $miss.form==1223 and
      $miss.entry==[2,7,0,0,0] and $miss.raw==$miss.proposal_raw and $miss.stock_source>$end and
      $prompt[$miss.stock_source]==$miss.emitted and $miss.emitted==$miss.stock_token and
      $miss.fallback==false and $pass.terminal=="exhausted"); "first error provenance "+$id) |
    {empty_read:$pass.empty_read, discarded:$pass.discarded, next:[$pass.assistant_next[]|.status],
     latch:$e.status, ladder:$e.ladder_winner, wrong:$we.status, period:$h.period.index,
     release:({index:$h.release.index, state:$h.release.state, outcome:$h.release.outcome,
       stock:$h.release.step.stock_token, emitted:$h.release.step.emitted, fallback:$h.release.step.fallback}),
     third:($pass.third_period | if .==null then null else
       {policy, original_state:.original_lookup.state, original_outcome:.original_lookup.outcome,
       index:.original_lookup.index, installed:[.placements[]|.status], supplied_state:.state_lookup.state,
       supplied_outcome:.state_lookup.outcome, emitted:.actual_token, original:.original_token} end),
     first_wrong:$offset, gold:$g.gold[$offset // 999], emitted:$pass.reply[$offset // 999],
     probe_placement:$pass.post_home_probe.placements[0].origin, probe_same_native_opener:$pass.post_home_probe.job_anchor.same_native_opener,
     first_wrong_source:$miss.stock_source, first_wrong_entry:$miss.entry, first_wrong_fallback:$pass.steps[$offset // 999].fallback, first_wrong_stock:$pass.steps[$offset // 999].stock_token,
     terminal:$pass.terminal, base_wrong:difference($bp.reply;$g.gold), base_terminal:$bp.terminal}]}]
