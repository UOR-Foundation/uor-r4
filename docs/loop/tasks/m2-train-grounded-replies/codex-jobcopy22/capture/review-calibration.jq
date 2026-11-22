def strip_observation: del(.job_copy);
def strip_row: .baseline.passes |= map(strip_observation);
def require($ok; $id; $why): if $ok then . else error($id + " " + $why) end;
INDEX($manifest[0][]; .id) as $labels |
INDEX($spans[0][]; .id) as $physical |
. as $prior | $advance[0] as $a | $persistent[0] as $p |
require(($prior|length)==384 and ($a|length)==384 and ($p|length)==384; "panel"; "coverage") |
require(($a|map(strip_row))==$prior; "panel"; "predecessor/advance whole-raw replay") |
[range(384) as $r |
  $prior[$r].id as $id | $labels[$id].ending as $ending |
  $physical[$id] as $span | $a[$r] as $base | $p[$r] as $copy |
  require($base.id==$id and $copy.id==$id and $copy.prompt==$base.prompt; $id; "row identity") |
  if $ending != "job" then
    require(($copy|strip_row)==($base|strip_row) and all($copy.baseline.passes[];
      .job_copy==null and .job_advance.event.status!="advanced"); $id; "present/now guard absence and whole-row trace")
  else
    require(($copy.baseline.passes|length)>=1 and $copy.baseline.passes[0].job_copy!=null;
      $id; "missing armed job first pass")
  end |
  range($copy.baseline.passes|length) as $n |
  $copy.baseline.passes[$n] as $pass |
  $base.baseline.passes[$n] as $stock |
  $pass.job_copy as $witness |
  if $witness == null then
    require(all($pass.steps[]; .action!="job_value_copy"); $id; "unwitnessed copy") |
    {ending:$ending,pass:$n,kind:"unarmed"}
  else
    $witness.arm_index as $arm | $span.job_value_end as $period |
    $witness.release.index as $release |
    $pass.steps[$release+1] as $next |
    (if $pass.exhaustion.index==$release+1 then $pass.exhaustion else null end) as $exhaustion |
    require($ending=="job" and $witness.mode=="persistent" and $witness.first_source==11 and
      $witness.period_source==$period and $pass.job_advance.event.status=="advanced" and
      $pass.job_advance.event.index==$arm and $pass.job_advance.event.incoming_cursor==11 and
      $pass.job_advance.event.lookup_cursor==11 and $pass.job_advance.event.native.source==11 and
      $pass.job_advance.event.supplied.source==12 and $pass.steps[$arm-1].action=="job_value_user" and
      $pass.steps[$arm-1].source==11 and $pass.steps[$arm].action=="job_value_advance" and
      (if $n==0 then $pass.steps[:$arm+1]==$stock.steps[:$arm+1] and $pass.reply[:$arm+1]==$stock.reply[:$arm+1] else true end);
      $id; "guard provenance and shared prefix including advance") |
    require($witness.release == {index:($arm+$period-12),token:$copy.prompt[$period],source:$period} and
      ($witness.reads|map(.source))==[range(12;$period+1)] and
      all($witness.reads[]; . as $read | $pass.steps[$read.index] as $step |
        $read.index==$arm+$read.source-12 and $read.token==$copy.prompt[$read.source] and
        $step.source==$read.source and $step.raw[21]==$read.source and $step.emitted==$read.token and
        $step.raw[22]==$read.token and $step.raw[16:21]==$read.entry and $pass.reply[$read.index]==$read.token and
        $step.incoming_cursor==$read.source-1 and $step.lookup_cursor==$read.source-1 and
        (if $read.source==12 then $step.kind==7 else $step.kind==8 and $step.action=="job_value_copy" end)) and
      ([$pass.steps[]|select(.action=="job_value_copy")|.index]==[range($arm+1;$release+1)]) and
      ([$witness.reads[]|select(.token==$copy.prompt[$period])|.source]==[$period]);
      $id; "actual monotonic in-span reads and sole terminating source period") |
    require($witness.next_lookup==$next and
      $witness.next_exhaustion==$exhaustion and
      (if $next!=null then $next.index==$release+1 and $next.incoming_cursor==$period and
        $next.lookup_cursor==$period and $next.action!="job_value_copy" and $next.release_pending==false and
        $next.emitted==$pass.reply[$release+1] and $next.raw[22]==$next.emitted and
        (if $next.source!=null then $next.raw[21]==$next.source and
          (($copy.prompt+$pass.reply[:$release+1])[$next.source])==$next.emitted
        else $next.raw[21]==4294967295 end)
      elif $exhaustion!=null then $exhaustion.incoming_cursor==$period and $exhaustion.lookup_cursor==$period and
        $exhaustion.release_pending==false and $pass.terminal=="exhausted"
      else false end);
      $id; "organic lookup/exhaustion inherits source period") |
    {ending:$ending,pass:$n,kind:"released",value_tokens:($period-11),post_release_action:($next.action // "exhausted"),
      post_release_source:($next.source // null),terminal:$pass.terminal}
  end] |
group_by(.ending,.pass,.kind) |
map({ending:.[0].ending,pass:.[0].pass,kind:.[0].kind,rows:length,
  value_tokens:(map(.value_tokens // empty)|unique), post_release_actions:(map(.post_release_action // empty)|unique),
  post_release_sources:(map(.post_release_source)|unique), terminals:(map(.terminal // empty)|unique)})
