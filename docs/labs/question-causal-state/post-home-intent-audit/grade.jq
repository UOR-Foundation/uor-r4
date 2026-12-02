include "common";

def policies: ["baseline","empty-neutral","eos-nothing","job-nothing","eos-neutral",
               "job-neutral","both-neutral","both-neutral-reversed"];
def old_grade($g;$trace;$job;$home):
  $trace.reply as $reply | $g.gold as $gold | ($job|length) as $k |
  first_difference($reply;$gold) as $first |
  ($reply[:$k]==$job) as $through |
  {reply:$reply,first:$first,expected:(if $first==null then null else $gold[$first] end),
   actual:(if $first==null then null else $reply[$first] end),exact:($first==null),
   phase:(if $first==null then "exact" elif $first<$k then "first_sentence"
          elif $first==$k then "after_period" else "later_in_reply" end),
   through_period:$through,boundary_actual:$reply[$k],
   boundary_correct:($through and $reply[$k]==$gold[$k]),
   through_text:($reply[:($gold|length)-1]==$gold[:-1]),ended_eos:($reply[-1]==1),
   through_job:$through,through_home:($reply[:($home|length)]==$home),
   terminal:$trace.passes[-1].terminal,pass_count:($trace.passes|length),
   wrong_step:(if $first==null then null else $trace.steps[$first] end)};
def source_grade($d;$trace;$start;$period):
  $trace.passes[-1].home_entry as $e |
  if ($e.rebased|not) then
     {entry:null,source_run:null,first_missing_address:null,full_addressed_span:false}
  else
    $e.index as $k |
    ($period-$start+1) as $width |
    $d.prompt[$start:$period+1] as $token_span |
    ([range(0;$width) | select($trace.steps[$k+.].source!=$start+. or
                                 $trace.reply[$k+.]!=$token_span[.])][0] // $width) as $length |
    ([range(0;$width) | select($trace.reply[$k+.]!=$token_span[.])][0] // $width) as $surface |
    {entry:$k,source_run:$length,full_addressed_span:($length==$width),surface_run:$surface,
     first_missing_address:(if $length==$width then null else
       {offset:($k+$length),expected_address:($start+$length),expected_token:$token_span[$length],
        actual:$trace.steps[$k+$length]} end),span_width_with_period:$width,
     entry_step:$trace.steps[$k],after_home_period:(if $surface==$width then $trace.steps[$k+$width] else null end)}
  end;
def transition($g;$d;$t;$job;$home):
  $t.passes[-1] as $pass |
  $pass.home_release_lookup as $look | $pass.post_home_probe as $probe |
  ($home|length) as $k |
  $t.steps[$k] as $s |
  {form_route:$t.form_route,
   release_index:$pass.home_span.release_index,
   lookup:($look|if .==null then null else
       {state,history,lookup_cursor,ahead,original_forms,forms,empty_read,reads,rows,winner,outcome} end),
   placements:($probe.placements // []),
   role_words:$t.reply[$k:$k+3],
   job_opener:($t.reply[:$k]==$home and $t.reply[$k:$k+3]==[2997,1541,435]),
   first_job_value:($t.reply[:$k+3]==($home+$job[:3]) and $t.reply[$k+3]==$job[3]),
   first_job_value_is_original_source:($t.reply[:$k+3]==($home+$job[:3]) and
       $t.reply[$k+3]==$job[3] and $t.steps[$k+3].source==$d.job_entry_start),
   third_job_value:($t.reply[:$k+($job|length)]==($home+$job)),
   third_job_value_addresses:(if $g.intent=="extend" and $t.reply[:$k+3]==($home+$job[:3]) then
     [$t.steps[$k+3:$k+($job|length)][].source] else null end),
   first_after_home:(if $t.reply[:$k]==$home then $s else null end)};
def grade_row($g;$m;$trace;$d;$source;$job;$home;$cap):
  require($g.id==$m.id and $g.pair_id==$m.pair_id and $g.intent==$m.intent and
    $g.wording==$m.wording and $g.job==$m.job_value and $g.home==$m.home_value and $g.answer==$m.answer and
    valid_gold($g.gold) and ($g.gold|length)==$cap.tokens_through_eos and
    ($g.gold|length)<=48 and $g.job_boundary==($job|length) and $g.home_boundary==($home|length) and
    $job[-1]==16 and $home[-1]==16 and $home[0:($job|length)]==$job and
    $home[($job|length):($job|length)+3]==[617,2097,315] and
    $g.gold==(if $g.intent=="continue" then $home else $home+$job end)+[1] and
    $g.reached==($trace!=null);
    "gold, cap receipt or reach differs \($g.id)") |
  if $g.reached then
    $source.home_entry_start as $start | $source.home_value_end as $period |
    require($g.home_span==[$start,$period] and
      $d.prompt[$start:$period+1]==$home[($job|length)+3:] and
      $d.prompt[$d.job_entry_start:$d.job_entry_start+($job|length)-3]==$job[3:] and
      ($g.arms|keys)==(policies|sort);
      "numeric source address or grade arms differ \($g.id)") |
    $g + {arms:(reduce policies[] as $p ({};
      $trace.arms[$p] as $t |
      (old_grade($g;$t;$job;$home)+source_grade($d;$t;$start;$period)) as $actual |
      require($actual==($g.arms[$p]|del(.text,.expected_piece,.actual_piece));
        "independent grade mismatch \($g.id)/\($p)") |
      .[$p]=$actual+{transition:transition($g;$d;$t;$job;$home)}))}
  else
    require($g.arms=={} and $d==null and $source==null;"unreached row has a reply") |
    $g
  end;
def metric($rows;$policy):
  [$rows[] | {grade:.arms[$policy],home:.home_boundary}] |
  {rows:length,exact:([.[]|select(.grade.exact)]|length),
   through_home:([.[]|select(.grade.through_home)]|length),
   through_job:([.[]|select(.grade.through_job)]|length),
   earlier_error:([.[]|select(.grade.first!=null and .grade.first<.home)]|length),
   at_home_end_error:([.[]|select(.grade.first==.home)]|length),
   later_error:([.[]|select(.grade.first!=null and .grade.first>.home)]|length),
   full_source_span:([.[]|select(.grade.full_addressed_span)]|length),
   reached_post_home:([.[]|select(.grade.transition.release_index!=null)]|length),
   job_opener:([.[]|select(.grade.transition.job_opener)]|length),
   first_job_value:([.[]|select(.grade.transition.first_job_value)]|length),
   first_job_value_is_original_source:([.[]|select(.grade.transition.first_job_value_is_original_source)]|length),
   third_job_value:([.[]|select(.grade.transition.third_job_value)]|length),
   lookup_outcomes:([.[]|.grade.transition as $t| [$t.lookup.outcome,$t.first_after_home.emitted,
       $t.first_after_home.source,$t.lookup.winner.form]]|group_by(.)|map({outcome:.[0],rows:length})),
   errors:([.[]|[.grade.first,.grade.expected,.grade.actual]]|group_by(.)|map({error:.[0],rows:length}))};
def shape($look):
  $look|{history,lookup_cursor,ahead,forms,empty_read,reads,state};
def ordered_keys($look):
  [$look.rows[]|{tier,form,form_index,history,tail,empty,stage}];
def chosen($t):
  $t|{outcome:.lookup.outcome,form:.lookup.winner.form,entry:.lookup.winner.entry,
      token:.first_after_home.emitted,source:.first_after_home.source};
def measure_pair($pair;$policy):
  (INDEX($pair[];.intent)) as $p |
  $p.continue.arms[$policy] as $c | $p.extend.arms[$policy] as $e |
  $c.transition as $ct | $e.transition as $et |
  {pair_id:$p.continue.pair_id,continue_exact:$c.exact,extend_exact:$e.exact,
   first_divergence:first_difference($c.reply;$e.reply),
   same_route:($ct.form_route==$et.form_route),
   both_released:($ct.lookup!=null and $et.lookup!=null),
   same_query:(if $ct.lookup==null or $et.lookup==null then null
                else shape($ct.lookup)==shape($et.lookup) end),
   same_row_keys:(if $ct.lookup==null or $et.lookup==null then null
                else ordered_keys($ct.lookup)==ordered_keys($et.lookup) end),
   same_row_contents:(if $ct.lookup==null or $et.lookup==null then null
                else $ct.lookup.rows==$et.lookup.rows end),
   same_action:(if $ct.lookup==null or $et.lookup==null then null
                else chosen($ct)==chosen($et) end)};
def pair_metrics($pairs;$policy):
  [$pairs[]|measure_pair(.;$policy)] |
  {paired_exact:([.[]|select(.continue_exact and .extend_exact)]|length),
   same_route:([.[]|select(.same_route)]|length),
   jointly_released:([.[]|select(.both_released)]|length),
   equal_ordered_queries:([.[]|select(.same_query)]|length),
   equal_ordered_keys:([.[]|select(.same_row_keys)]|length),
   equal_row_contents:([.[]|select(.same_row_contents)]|length),
   equal_selected_actions:([.[]|select(.same_action)]|length),rows:.};

only_document("grades";$grades) as $grade |
only_document("audit";$audit).rows as $a |
only_document("manifest";$manifest) as $m |
only_document("dispatch";$dispatch).rows as $d |
only_document("source spans";$spans) as $s |
only_document("cap receipt";$cap) as $c |
($grade.rows) as $g | ([$g[].id]|sort) as $ids |
([$g[]|select(.reached)|.id]|sort) as $reached |
require($grade.pairs==64 and ($ids|length)==128 and $ids==($ids|unique) and
    $ids==([$m[].id]|sort) and $ids==([$c[].id]|sort) and $reached==([$a[].id]|sort) and
    $reached==([$d[].id]|sort) and $reached==([$s[].id]|sort); "grade coverage differs") |
(INDEX($a[];.id)) as $a | (INDEX($m[];.id)) as $m | (INDEX($d[];.id)) as $d |
(INDEX($s[];.id)) as $s | (INDEX($c[];.id)) as $c |
($g|group_by(.pair_id)) as $sets |
require(($sets|length)==64 and all($sets[]; length==2 and (map(.intent)|sort)==["continue","extend"] and
    (map(.job)|unique|length)==1 and (map(.home)|unique|length)==1 and (map(.wording)|unique|length)==1);
    "grade pair contents differ") |
[$sets[] as $set |
    (INDEX($set[];.intent)) as $by_intent |
    ($by_intent.continue.gold[:-1]) as $home | ($home[:$by_intent.continue.job_boundary]) as $job |
    $set[] as $g | grade_row($g;$m[$g.id];$a[$g.id];$d[$g.id];$s[$g.id];$job;$home;$c[$g.id])] as $rows |
($rows|group_by(.pair_id)) as $sets |
{attempted:($ids|length),reached:($reached|length),pairs:($sets|length),
 classes:(reduce ("continue","extend") as $intent ({}; [$rows[]|select(.reached and .intent==$intent)] as $r |
   .[$intent]=(reduce policies[] as $p ({}; .[$p]=metric($r;$p))))),
 paired:(reduce policies[] as $p ({}; .[$p]=pair_metrics($sets;$p))),rows:$rows}
