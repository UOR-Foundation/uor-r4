include "common";

def policies: ["baseline","copy","release","both"];
def pair_members($intent):
  if $intent=="first" then ["stop","continue"] else ["continue","extend"] end;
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
def provenance($trace):
  $trace.passes[-1] as $p |
  $p.home_span as $span |
  $p.home_release_lookup as $lookup |
  {copy_actions:([$span.events[]|select(.copy_action=="native_next")]|length),
   incidental_address_matches:([$span.events[]|select(.copy_action=="observed" and .source_matches)]|length),
   surface_period:($span.period_index!=null),
   addressed_period:(any($span.events[];.index==$span.period_index and .source_matches)),
   observer_stop:$span.stop,release_index:$span.release_index,
   release_outcome:$lookup.outcome,release_token:(if $lookup==null then null else $trace.steps[$lookup.index].emitted end),
   release_source:(if $lookup==null then null else $trace.steps[$lookup.index].source end)};
def grade_row($g;$m;$trace;$d;$source;$job;$home;$cap):
  require($g.id==$m.id and $g.pair_id==$m.pair_id and $g.intent==$m.intent and
    $g.wording==$m.wording and $g.job==$m.job_value and $g.home==$m.home_value and $g.answer==$m.answer and
    valid_gold($g.gold) and ($g.gold|length)==$cap.tokens_through_eos and
    ($g.gold|length)<=48 and $g.job_boundary==($job|length) and $g.home_boundary==($home|length) and
    $job[-1]==16 and $home[-1]==16 and $home[0:($job|length)]==$job and
    $home[($job|length):($job|length)+3]==[617,2097,315] and
    $g.gold==(if $g.intent=="stop" then $job else if $g.intent=="continue" then $home else $home+$job end end)+[1] and
    $g.reached==($trace!=null);
    "gold, cap receipt or reach differs \($g.id)") |
  if $g.reached then
    $source.home_entry_start as $start | $source.home_value_end as $period |
    require($g.home_span==[$start,$period] and
      $d.prompt[$start:$period+1]==$home[($job|length)+3:] and
      $d.prompt[$d.job_entry_start:$d.job_entry_start+($job|length)-3]==$job[3:] and
      ($g.arms|keys)==["baseline","both","copy","release"];
      "numeric source address or grade arms differ \($g.id)") |
    $g + {arms:(reduce policies[] as $p ({};
      $trace.arms[$p] as $t |
      (old_grade($g;$t;$job;$home)+source_grade($d;$t;$start;$period)) as $actual |
      require($actual==($g.arms[$p]|del(.text,.expected_piece,.actual_piece));
        "independent grade mismatch \($g.id)/\($p)") |
      .[$p]=$actual+provenance($t)))}
  else
    require($g.arms=={} and $d==null and $source==null;"unreached row has a reply") |
    $g
  end;
def metrics($rows;$policy):
  $rows|map(.arms[$policy]) |
  {rows:length,exact:([.[]|select(.exact)]|length),
   through_text:([.[]|select(.through_text)]|length),
   through_job:([.[]|select(.through_job)]|length),
   through_home:([.[]|select(.through_home)]|length),
   entered:([.[]|select(.entry!=null)]|length),
   full_source_span:([.[]|select(.full_addressed_span)]|length),
   incidental_address_matches:(map(.incidental_address_matches)|add // 0),
   surface_home_period:([.[]|select(.surface_period)]|length),
   addressed_home_period:([.[]|select(.addressed_period)]|length),
   post_home_release:([.[]|select(.release_index!=null)]|length),
   post_home_native_form_eos:([.[]|select(.release_outcome=="form" and .release_token==1)]|length),
   post_home_ladder_eos:([.[]|select(.release_outcome=="ladder" and .release_token==1)]|length),
   post_home_ladder_other:([.[]|select(.release_outcome=="ladder" and .release_token!=1)]|length),
   errors:([.[]|[.first,.expected,.actual]]|group_by(.)|map({error:.[0],rows:length}))};

def contrasts($rows;$reference;$treatment):
  [$rows[] | {old:.arms[$reference],new:.arms[$treatment],home:.home_boundary}] |
  {changed_reply:([.[]|select(.old.reply!=.new.reply)]|length),
   exact_gained:([.[]|select((.old.exact|not) and .new.exact)]|length),
   exact_lost:([.[]|select(.old.exact and (.new.exact|not))]|length),
   earlier_first_error:([.[]|select(.new.first!=null and
      (.old.first==null or .new.first<.old.first))]|length),
   later_first_error:([.[]|select(.old.first!=null and
      (.new.first==null or .new.first>.old.first))]|length),
   post_home_eos_blocked_continuation:([.[]|select(.new.through_home and .new.first==.home and
      .new.expected!=1 and .new.actual==1 and .old.reply[.home]!=1)]|length)};

only_document("grades";$grades) as $grade |
only_document("audit";$audit).rows as $a |
only_document("manifest";$manifest) as $m |
only_document("dispatch";$dispatch).rows as $d |
only_document("source spans";$spans) as $s |
only_document("cap receipt";$cap) as $c |
($grade.rows) as $g | ([$g[].id]|sort) as $ids |
([$g[]|select(.reached)|.id]|sort) as $reached |
require($grade.triplets==64 and ($ids|length)==192 and $ids==($ids|unique) and
    $ids==([$m[].id]|sort) and $ids==([$c[].id]|sort) and $reached==([$a[].id]|sort) and
    $reached==([$d[].id]|sort) and $reached==([$s[].id]|sort); "grade coverage differs") |
(INDEX($a[];.id)) as $a | (INDEX($m[];.id)) as $m | (INDEX($d[];.id)) as $d |
(INDEX($s[];.id)) as $s | (INDEX($c[];.id)) as $c |
($g|group_by(.pair_id)) as $sets |
require(($sets|length)==64 and all($sets[]; length==3 and (map(.intent)|sort)==["continue","extend","stop"] and
    (map(.job)|unique|length)==1 and (map(.home)|unique|length)==1 and (map(.wording)|unique|length)==1);
    "grade triplet contents differ") |
[$sets[] as $set |
    (INDEX($set[];.intent)) as $by_intent |
    ($by_intent.stop.gold[:-1]) as $job | ($by_intent.continue.gold[:-1]) as $home |
    $set[] as $g | grade_row($g;$m[$g.id];$a[$g.id];$d[$g.id];$s[$g.id];$job;$home;$c[$g.id])] as $rows |
($rows|group_by(.pair_id)) as $sets |
{attempted:($ids|length),reached:($reached|length),triplets:($sets|length),
 classes:(reduce ("stop","continue","extend") as $intent ({}; [$rows[]|select(.reached and .intent==$intent)] as $r |
   .[$intent]=(reduce policies[] as $p ({}; .[$p]=metrics($r;$p))))),
 deltas:(reduce ("stop","continue","extend") as $intent ({}; [$rows[]|select(.reached and .intent==$intent)] as $r |
   .[$intent]={copy_over_baseline:contrasts($r;"baseline";"copy"),
      release_over_baseline:contrasts($r;"baseline";"release"),
      release_over_copy:contrasts($r;"copy";"both"),copy_over_release:contrasts($r;"release";"both")})),
 exact_pairs:(reduce policies[] as $p ({}; .[$p]=
   (reduce ("first","second","triplet") as $stage ({};
     .[$stage]=([$sets[]|select(all(.[]|select($stage=="triplet" or
        (.intent as $i|pair_members($stage)|index($i)!=null)); .arms[$p].exact))]|length))))),
 rows:$rows}
