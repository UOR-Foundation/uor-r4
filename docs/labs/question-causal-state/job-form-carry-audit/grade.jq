include "common";

def policies: ["baseline","job-neutral","form","history","both"];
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
def trim: del(.text,.expected_piece,.actual_piece);
def native_third($pass;$job;$home;$d):
  ($home|length) as $anchor |
  [$pass.steps[$anchor+3:$anchor+($job|length)][]|.source] as $addresses |
  ([$d.job_entry_start|range(.;.+($job|length)-3)]) as $expected |
  {beyond_anchor:($pass.reply[:$anchor+1]==($home+[$job[0]]) and ($pass.reply|length)>$anchor+1),
   job_opening:($pass.reply[:$anchor+3]==($home+$job[:3])),
   full_third_text:($pass.reply[:$anchor+($job|length)]==($home+$job)),
   full_third_addressed:($pass.reply[:$anchor+($job|length)]==($home+$job) and $addresses==$expected),
   third_addresses:(if $pass.reply[:$anchor+3]==($home+$job[:3]) then $addresses else null end)};
def native_miss($pass):
  ([$pass.miss_events[]|select(.resolution=="unresolved")][0]) as $miss |
  if $miss==null then null
  else ($pass.job_carry.anchor_index) as $anchor |
    {index:$miss.index,offset_from_anchor:(if $anchor==null then null else $miss.index-$anchor end),
     form:$miss.form,tier:$miss.tier,entry:$miss.entry,
     dependency:$miss.dependency,witness:$miss.decision.witness,
     source:$pass.steps[$miss.index].source,proposed_source:($pass.steps[$miss.index].proposal_raw[21]|word_option),
     token:$pass.steps[$miss.index].emitted,action:$miss.decision.action}
  end;
def pass_grade($g;$d;$job;$home;$p;$given):
  (old_grade($g;($p+{passes:[$p]});$job;$home)|del(.pass_count,.through_job)) as $base |
  ($base+{discarded:$p.discarded,entry:$p.home_entry.index,anchor:$p.job_carry.anchor_index}) as $grade |
  require($grade==($given|trim);"independent retained/discarded pass grade differs \($g.id)") |
  $grade+native_third($p;$job;$home;$d)+{
   first_unresolved:native_miss($p),
   carry_first_lookup:$p.job_carry.decisions[0].lookup,
   carry_first_emission:($p.job_carry.decisions[0]|{emitted_token,emitted_source}),
   carry_end:$p.job_carry.end,
   restored_global:($p.job_carry.restore_lookup!=null)};
def arm_grade($g;$d;$trace;$job;$home;$start;$period;$given):
  (old_grade($g;$trace;$job;$home)+source_grade($d;$trace;$start;$period)) as $actual |
  require($actual==($given|trim|del(.pass_scores)) and
         ($trace.passes|length)==($given.pass_scores|length);
         "independent overall grade differs \($g.id)") |
  $actual + {pass_scores:[range(0;$trace.passes|length) as $i |
    pass_grade($g;$d;$job;$home;$trace.passes[$i];$given.pass_scores[$i])]};
def arm_deltas($arms):
  reduce ("form","history","both") as $policy ({};
    $arms["job-neutral"].pass_scores[0] as $a | $arms[$policy].pass_scores[0] as $b |
    .[$policy]={first_token_difference:first_difference($a.reply;$b.reply),
      first_lookup_changed:($a.carry_first_lookup!=$b.carry_first_lookup),
      first_source_changed:($a.carry_first_emission.emitted_source!=$b.carry_first_emission.emitted_source)});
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
    (reduce policies[] as $p ({};
      .[$p]=arm_grade($g;$d;$trace.arms[$p];$job;$home;$start;$period;$g.arms[$p]))) as $arms |
    $g + {arms:$arms,first_pass_contrasts:arm_deltas($arms)}
  else
    require($g.arms=={} and $d==null and $source==null;"unreached row has a reply") |
    $g
  end;
def pass_metrics($passes):
  {passes:($passes|length),
   exact:([$passes[]|select(.exact)]|length),
   through_home:([$passes[]|select(.through_home)]|length),
   home_entered:([$passes[]|select(.entry!=null)]|length),
   anchors:([$passes[]|select(.anchor!=null)]|length),
   discarded_anchors:([$passes[]|select(.anchor!=null and .discarded)]|length),
   beyond_anchor:([$passes[]|select(.beyond_anchor)]|length),
   third_opening:([$passes[]|select(.job_opening)]|length),
   third_text:([$passes[]|select(.full_third_text)]|length),
   third_exact_address:([$passes[]|select(.full_third_addressed)]|length),
   restored_global:([$passes[]|select(.restored_global)]|length),
   first_carry_emissions:([$passes[]|select(.anchor!=null)|
     [.carry_first_emission.emitted_token,(.carry_first_emission.emitted_source!=null),.carry_first_lookup.winner.form]]|
     group_by(.)|map({emission:.[0],rows:length})),
   errors:([$passes[]|[.first,.expected,.actual]]|group_by(.)|map({error:.[0],rows:length})),
   misses_at_anchored_passes:([$passes[]|select(.anchor!=null and .first_unresolved!=null) |
     .first_unresolved|[.offset_from_anchor,.form,.entry,.dependency.kind,.dependency.failure,.token]]|
     group_by(.)|map({miss:.[0],rows:length}))};
def metric($rows;$policy):
  ($rows|map(.arms[$policy])) as $arms |
  {retained:pass_metrics([$arms[].pass_scores[-1]]),
   first:pass_metrics([$arms[].pass_scores[0]]),
   all:pass_metrics([$arms[].pass_scores[]]),
   retry_removed_anchor:([$arms[]|select((.pass_scores|length)==2 and
     .pass_scores[0].anchor!=null and .pass_scores[0].discarded and .pass_scores[1].anchor==null)]|length)};
def pair_exact($triplets;$policy;$pass;$variant):
  [$triplets[]|
    select(all(.[]|select($variant=="triplet" or .intent=="continue" or .intent==$variant);
      .arms[$policy].pass_scores[$pass].exact))]|length;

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
require(($sets|length)==64 and all($sets[]; length==3 and (map(.intent)|sort)==["away","continue","near"] and
    (map(.job)|unique|length)==1 and (map(.home)|unique|length)==1 and (map(.wording)|unique|length)==1);
    "graded triplet contents differ") |
[$sets[] as $set |
    (INDEX($set[];.intent)) as $by_intent |
    ($by_intent.continue.gold[:-1]) as $home | ($home[:$by_intent.continue.job_boundary]) as $job |
    $set[] as $g | grade_row($g;$m[$g.id];$a[$g.id];$d[$g.id];$s[$g.id];$job;$home;$c[$g.id])] as $rows |
($rows|group_by(.pair_id)) as $sets |
{attempted:($ids|length),reached:($reached|length),triplets:($sets|length),
 classes:(reduce ("continue","near","away") as $intent ({}; [$rows[]|select(.reached and .intent==$intent)] as $r |
   .[$intent]=(reduce policies[] as $p ({}; .[$p]=metric($r;$p))))),
 exact_pairs:(reduce policies[] as $p ({}; .[$p]=
   (reduce ("near","away","triplet") as $v ({}; .[$v]={first:pair_exact($sets;$p;0;$v),retained:pair_exact($sets;$p;-1;$v)})))),
 rows:$rows}
