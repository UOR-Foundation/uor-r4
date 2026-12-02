def piece: if .==null then null elif .==1 then "<EOS>" else $pieces[0][.]|implode end;
def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def unresolved($p):[$p.miss_events|to_entries[]|select(.value.resolution=="unresolved")|[.key,.value.index,.value.form]];
def summary: {rows:length,first_exact:n(.exact),returned_exact:n(.ret),retries:n(.retry),first_eos:n(.eos),returned_eos:n(.returned_eos),
 first_steps:(map(.steps[0])|add//0),second_steps:(map(.steps[1])|add//0),total_steps:(map(.steps|add)|add//0),
 exact_discard:n(.exact and .retry),inexact_retained:n((.exact|not) and (.retry|not)),rescues:n((.exact|not) and .retry and .ret),
 later_event_rows:n((.later_events|length)>0),later_unresolved_rows:n((.later|length)>0),wrong_first:hist(.first_wrong),wrong_return:hist(.returned_wrong)};
($raw[0]|INDEX(.id)) as $r|($control[0]|INDEX(.id)) as $b|($positive[0]|INDEX(.id)) as $g|($reference[0]|INDEX(.id)) as $ref|($conditions[0]|INDEX(.id)) as $c|
map(. as $s|$s.id as $id|$r[$id] as $w|$b[$id] as $base|$c[$id] as $cond|$ref[$id].gold as $gold |
 $w.baseline.passes[0] as $p|$base.baseline.passes[0] as $clean|$g[$id].baseline.passes[0].period_evidence as $v|
 ($v.status=="accepted") as $target | ([$gold|to_entries[]|select(.value==16)|.key][1]+1) as $k |
 $p.steps[$k] as $z|$clean.steps[$k] as $old | $s.job as $job |
 ($arm|startswith("wrong-")) as $challenge|($target and $challenge) as $fault|
 (unresolved($p)) as $unresolved|
 (first(range(0;([($p.steps|length),($clean.steps|length)]|min)) as $i|select($p.steps[$i].source!=$clean.steps[$i].source)|$i)//null) as $source_diff|
 {id:$id,target:$target,applied:($p.suffix_read!=null),exact:.passes[0].physical,ret:.passes[-1].physical,retry,
  steps:[($p.steps|length),([$w.baseline.passes[1:][]|.steps|length]|add//0)],
  eos:($p.terminal=="eos" and $p.reply[-1]==1),returned_eos:($w.baseline.passes[-1]|.terminal=="eos" and .reply[-1]==1),
  first_wrong:(.passes[0].wrong|if .==null then null else [.[0],(.[1]|piece),(.[2]|piece)] end),
  returned_wrong:(.passes[-1].wrong|if .==null then null else [.[0],(.[1]|piece),(.[2]|piece)] end),
  terminal:$cond.terminal_action,owed:$ref[$id].owed,pair:$cond.terminal_pair,fact:$cond.fact_id,question:$cond.question_id,
  boundary:$k,expected:($gold[$k]|piece),emitted:($z.emitted|piece),clean_source:$old.source,source:$z.source,job:$job,
  period_source:$p.steps[$k-1].source,source_diff:$source_diff,following_cursor:($p.steps[$k+1].incoming_cursor // (if $p.exhaustion.index==$k+1 then $p.exhaustion.incoming_cursor else null end)),
  end_offset:($p.steps|length),exhaustion:$p.exhaustion,
  source_control:(if $fault then $z.action=="post_home_wrong_source" and $z.emitted==$w.prompt[$job] and $z.source==$job
    and $z.emitted!=$old.emitted and $source_diff==$k else $source_diff==null end),
  prefix_ok:($p.steps[:$k]==$clean.steps[:$k] and (if $target then $v.period_index+1==$k and $p.steps[$k-1].source==$s.home_end and $p.reply[:$k]==$gold[:$k] else true end)),
  clean_scope:($fault or $w==$base),receipt_scope:(($p.suffix_read!=null)==$fault and all($w.baseline.passes[1:][];.suffix_read==null)),
  fallback:(if .retry and $base.baseline.empty_read_retry then $w.baseline.passes[1]==$base.baseline.passes[1] else null end),
  later_events:[$p.miss_events[]|select(.index>=$k)|[.index,.form,.resolution]],
  unresolved:$unresolved,later:[$unresolved[]|select(.[1]>=$k)],remaining_before:[$unresolved[]|select(.[1]<$k)],end:$p.terminal,
  gate:$p.period_evidence.status,cleared:($p.period_evidence.resolved_ordinals//[])} ) |
if any(.[];(.prefix_ok|not) or (.source_control|not) or (.clean_scope|not) or (.receipt_scope|not) or .fallback==false)
then error("prefix, source, control reach or fallback mismatch") else . end |
{overall:summary,reached:(map(select(.target))|summary),unreached:(map(select(.target|not))|summary),
 by_boundary:(map(select(.target))|group_by(.expected)|map({expected:.[0].expected,counts:summary})),
 by_instruction:(map(select(.target))|group_by([.terminal,.owed])|map({terminal:.[0].terminal,owed:.[0].owed,counts:summary})),
 pairs:(group_by(.pair)|{n:length,first_exact:n(length==2 and all(.[];.exact)),returned_exact:n(length==2 and all(.[];.ret))}),
 target_events:(map(select(.target))|{retry_reasons:hist([.remaining_before,.later,.retry]),emissions:hist([.expected,.emitted]),
  clean_sources:hist(.clean_source),offered_sources:hist(.source),next_cursor:hist(.following_cursor),terminal:hist(.end),exhaust_dist:hist(if .exhaustion!=null then .exhaustion.index-.boundary else null end),later_events:hist(.later_events),gates:hist([.gate,.cleared])}),
 examples:(map(select(.target))|group_by([.expected,.ret,.retry])|map(.[0]))}
