def event: .role_handoff.pending_action.home_value;
def without_event: del(.role_handoff.pending_action.home_value);
def require($ok; $why): if $ok then . else error($why) end;
def read:
  if . == null then null else {form, entry, token:.emitted, source} end;
def stock_read:
  if .proposal_raw == null then null else
    {form:(.proposal_raw[2] | if . == 4294967295 then null else . end),
     entry:.proposal_raw[16:21], token:.stock_token, source:.stock_source}
  end;
def following_cursor($pass; $at):
  ($pass.steps[$at+1] // $pass.exhaustion).incoming_cursor;

.[0] as $baseline | .[1] as $auth | .[2] as $wrong |
($selection[0] | map({key:.id,value:.class}) | from_entries) as $classes |
require(($baseline|length)==138 and ($auth|length)==138 and ($wrong|length)==138; "row count") |
require($baseline == ($wrong|map(.baseline.passes |= map(without_event))); "wrong arm changed native execution") |
[
  range(0;138) as $r |
  $baseline[$r] as $row | $row.prompt as $prompt | $classes[$row.id] as $class |
  $auth[$r] as $ar | $wrong[$r] as $wr |
  require($row.id == $ar.id and $row.id == $wr.id; "row order") |
  require(($row.baseline.passes|length) == ($ar.baseline.passes|length);
    "changed historical retry dispatch " + $row.id) |
  range(0;($row.baseline.passes|length)) as $phase |
  $row.baseline.passes[$phase] as $bp | $ar.baseline.passes[$phase] as $ap |
  $wr.baseline.passes[$phase] as $wp | ($ap|event) as $ae | ($wp|event) as $we |
  require(($ae == null) == ($we == null); "different opportunity " + $row.id) |
  if $ae == null then
    require($ap == $bp; "changed unarmed path " + $row.id)
  else
    $ae.index as $i | $ae.expected_source as $home | $we.proposed_source as $rival |
    ($ap.role_handoff.pending_action.home_live) as $live |
    require($ap.reply[:$i] == $bp.reply[:$i] and $ap.steps[:$i] == $bp.steps[:$i] and
            $ae.live_index == $i-2 and $ae.in_index == $i-1 and $live.applied and
            $live.index == $i-2 and $live.expected_source == $ae.live_source and
            $ap.reply[$i-3:$i] == [617,2097,315] and
            $ap.steps[$i-2].source == $ae.live_source and $ap.steps[$i-1].stock_token == 315 and
            $ap.steps[$i-1].incoming_cursor == $ae.live_source and
            $ap.steps[$i-1].source == $ae.in_source and
            $ae.incoming_cursor == $ae.in_source and $ae.lookup_cursor == $ae.in_source;
      "changed pre-entry prefix or unauthenticated gate " + $row.id) |
    require($ae.native == ($bp.steps[$i]|stock_read) and $we.native == $ae.native and
        $ae.final == ($ap.steps[$i]|read) and $we.final == ($bp.steps[$i]|read) and
        $ae.downstream_cursor == following_cursor($ap;$i) and
        $we.downstream_cursor == following_cursor($bp;$i);
      "incorrect source or downstream receipt " + $row.id) |
    require($we.applied == false and
        (if $rival == null then $we.status == "rival_unavailable"
         else $we.status == "wrong_address" and $we.same_token and $rival == $we.job_source and
           $rival != $home and $prompt[$rival] == $prompt[$home] and
           $we.proposed_token == $prompt[$home] and $prompt[$rival-2:$rival] == [1541,435]
         end); "wrong source was not an original equal-token rival, or was accepted " + $row.id) |
    if $ae.applied then
      require($ae.status == "authenticated" and $ae.same_token and $ae.proposed_source == $home and
          $ae.proposed_token == $prompt[$home] and $prompt[$home-2:$home] == [2097,315] and
          $ae.old_active_cursor == $ap.steps[$i].active_before and $ae.old_active_cursor == null and
          $ap.steps[$i].action == "home_value_entry" and
          $ap.steps[$i].entry == [3,0,0,0,0] and $ap.steps[$i].source == $home and
          $ap.fourth_home.span.events[0].index == $i and
          $ap.fourth_home.span.events[0].copy_action == "native_entry" and
          $ap.fourth_home.span.events[0].actual_source == $home;
        "authenticated entry did not use the existing span " + $row.id) |
      require(all($ap.fourth_home.span.events[1:][]; . as $e |
          if $e.copy_action != "native_next" then true else
            $e.actual_source == $e.expected_source and
            $ap.steps[$e.index].incoming_cursor == $e.actual_source-1 and
            $ap.steps[$e.index].lookup_cursor == $e.actual_source-1 and
            $ap.steps[$e.index].source == $e.actual_source
          end); "existing span reported a non-contiguous native Next " + $row.id)
    else
      require(($ap|without_event) == $bp; "authorized observation changed native execution " + $row.id)
    end
  end |
  {class:($class // "compact"), phase:$phase, status:($ae.status // "absent"),
   foil:($we.status // "absent"), before:$bp.terminal, after:$ap.terminal,
   applied:($ae.applied // false), release:($ap.fourth_home.span.release_index // null),
   boundary:($ap.role_handoff.pending_action.home_live.boundary // null)}
] as $passes |
require(([$passes[] | select(.class=="residual")]|length) == 72 and
    all($passes[] | select(.class=="residual"); .applied and .foil=="wrong_address" and .before=="cap");
  "historical residuals did not exercise both genuine sites") |
require(all($passes[] | select(.class=="stop" or .class=="retry_stop"); .status=="absent");
  "home-value gate armed on a historical stop") |
{rows:($baseline|length), passes:($passes|length), baseline_byte_parity:true, refusal_parity:true,
 historical_controls:($selection[0]|group_by(.class)|map({class:.[0].class,rows:length})),
 receipts:($passes|group_by([.class,.phase,.status,.foil,.before,.after])|
    map(.[0] + {count:length} | del(.release,.boundary))),
 residual_release:([$passes[] | select(.class=="residual" and .release!=null)]|length),
 residual_eos:([$passes[] | select(.class=="residual" and .after=="eos")]|length)}
