def require($ok; $why): if $ok then . else error($why) end;
def scoped($pass; $step; $kind):
  [$pass.miss_events[] |
    select(.index == $step.index and .resolution == "unresolved" and .anchored and
      .form == 1223 and .form_index == 0 and .rank == 0 and .slot == 0 and .right >= 2 and
      .wrong == 0 and .dependency.kind == "pointer_stand" and
      .dependency.failure == "no_bound_stand" and .dependency.stand_by == "pair" and
      (if $kind == "entry" then .tier == "own" and .entry == [2,0,2,0,1085]
       else .tier == "shared" and .entry == [2,7,4,0,268] end))];
def cohort($event; $step; $kind):
  $step.proposal as $raw | $event.winner as $w |
  ($kind=="entry") as $entry |
  (($event.linked == true) and
   $raw[:3] == [(if $entry then 0 else 1 end),0,$event.form] and
   $raw[4] == (if $event.empty then 1 else 0 end) and $raw[5] == $event.tail and
   $raw[6:14] == $event.history and $raw[14] == $step.incoming_cursor and
   (if $entry and $event.empty then
      $w == null and $raw[16:] == [1,0,0,0,435,4294967295,435]
    else
      (if $entry then [1,[2,13,0,0,0]] else [2,[2,7,2,0,435]] end) as $fit |
      $w.origin == "selected_row" and
      ($w|{form,form_index,history,tail,empty}) == ($event|{form,form_index,history,tail,empty}) and
      $w.rank == $fit[0] and $w.slot == $fit[0] and $w.entry == $fit[1] and
      $w.right >= ([2,$w.minimum_right]|max) and $raw[16:23] == ($fit[1]+[$w.source,$w.token]) and
      ($entry or $w.source == $step.entry_source)
    end));
def control($old; $step; $record; $kind; $where):
  scoped($old;$step;$kind) as $candidates |
  (if $kind == "entry" then ["entry","both","wrong","stale"] else ["advance","both","wrong","stale"] end) as $enabled |
  ($enabled|index($arm) != null) as $active |
  (($kind == "entry" and $arm == "wrong") or ($kind == "advance" and $arm == "stale")) as $corrupt |
  if $step == null then
    require($record == null; $where+" presentation without physical " + $kind) |
    {accepted:[],rejected:0,offered:0}
  else
    require(($candidates|length) <= 1 and $record != null and
      $record.index == $step.index and $record.source == $step.source and
      $record.token == $step.token and $record.incoming_cursor == $step.incoming_cursor and
      $record.candidate_event == ($candidates[0].ordinal // null);
      $where+" physical identity or wrongly scoped " + $kind) |
    (if $active then
      if $kind == "entry" and $corrupt then
        require($record.presented_source == $step.rival and $step.rival != $step.source and
           $step.rival_token == $step.token and $record.presented_token == $step.token and
           $record.presented_cursor == $step.incoming_cursor and
           $record.outcome == "wrong_source_address";
           $where+" wrong entry did not present the same token at a different physical address")
      elif $kind == "advance" and $corrupt then
        require($record.presented_source == $step.source and $record.presented_token == $step.token and
          $record.presented_cursor == $step.incoming_cursor-1 and
          $record.outcome == "stale_cursor";
          $where+" stale advance altered evidence other than the cursor")
      else
        require($record.presented_source == $step.source and $record.presented_token == $step.token and
          $record.presented_cursor == $step.incoming_cursor;
          $where+" valid " + $kind + " was not presented")
      end
    else
      require([$record.presented_source,$record.presented_token,$record.presented_cursor] == [null,null,null] and
        $record.outcome == "disabled"; $where+" evidence offered for disabled " + $kind)
    end) |
    (if $active and ($corrupt|not) then
      if $candidates == [] then
        require($record.outcome == "no_scoped_miss"; $where+" unowned miss resolution") | []
      elif cohort($candidates[0];$step;$kind) then
        require($record.outcome == "accepted"; $where+" valid cohort rejected") | [$candidates[0].ordinal]
      else
        require($record.outcome == "unverified_miss_cohort"; $where+" wrong cohort accepted") | []
      end
    else [] end) as $accepted |
    {accepted:$accepted,
     rejected:(if $active and $corrupt then ($candidates|length) else 0 end),
     offered:(if $active then ($candidates|length) else 0 end)}
  end;
def compare_pass($old; $new; $where):
  control($old;$old.entry;$new.observation.entry;"entry";$where) as $entry |
  require(($new.observation.advance|length) == ($old.advance|length) and
    $new.observation.period_source == $old.entry.period;
    $where+" independent advance trace length mismatch") |
  [range(0;($old.advance|length)) as $i |
    control($old;($old.advance[$i]+{entry_source:$old.entry.source});
      $new.observation.advance[$i];"advance";$where)] as $advances |
  ([$advances[].accepted[]]) as $accepted_advance |
  require($new.miss_events == [$old.miss_events[] | .ordinal as $i |
    if $entry.accepted|index($i) != null then .resolution="entry_alternative"
    elif $accepted_advance|index($i) != null then .resolution="advance_alternative"
    else . end]; $where+" missing, spurious, or unrelated miss resolution") |
  {entry_offered:$entry.offered,entry_accepted:($entry.accepted|length),entry_rejected:$entry.rejected,
   advance_offered:([$advances[].offered]|add//0),
   advance_accepted:($accepted_advance|length),advance_rejected:([$advances[].rejected]|add//0)};
INDEX($prior[]; .id) as $old |
require(($current|length) == ($old|length); "comparison row coverage") |
[$current[] | . as $row | $old[.id] as $previous |
  require($previous != null and $previous.ending == $row.ending and $previous.intent == $row.intent;
    .id+" preserved row identity") |
  {id,ending,intent,first:compare_pass($previous.passes[0];.passes[0];.id+" first "),
   retry:(if (.passes|length)==2 then compare_pass($previous.passes[1];.passes[1];.id+" retry ") else null end)}] as $rows |
{rows:($rows|length), by_ending:($rows|group_by(.ending)|map(
  {ending:.[0].ending,rows:length,first:(reduce .[].first as $f ({}; reduce ($f|keys[]) as $k (.; .[$k] += $f[$k]))),
   retries:(map(select(.retry!=null))|length)}))}
