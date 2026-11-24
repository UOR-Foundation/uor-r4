def n(f):map(select(f))|length;
def dist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def tag($v;$i):if $i==null then null else $v[($i|tostring)] end;
def firstphase($r):
 $r.ret.wrong as $w|if ($r.answerable|not) then "no unique answer" elif $r.ret.exact then "exact" elif $r.withheld then "withheld"
 elif $w==null then "physical only" elif $w.i<3 then "opening" elif $w.i<=$r.ret.boundary.period then "value or period"
 elif $w.i==$r.ret.boundary.at then "after period" else "later" end;
($v[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $voc|
($before[0]|INDEX(.id)) as $b|($after[0]|INDEX(.id)) as $a|
($ref[0].rows|INDEX(.id)) as $refs|($o[0]|INDEX(.id)) as $or|
[$a[]|select(.reached)|. as $t|$b[.id] as $p|$refs[.id] as $w|
 {id,pair,request,conditions,actual:$t.true_span,present:$t.answerable,baseline:$p.selected,candidate:$t.selected,
   recover:($t.answerable and ($p.original|not) and $t.original),lost_span:($t.answerable and $p.original and ($t.original|not)),
   original:$t.original,base_exact:$p.ret.exact,exact:$t.ret.exact,new_exact:($t.ret.exact and ($p.ret.exact|not)),
   lost_exact:($p.ret.exact and ($t.ret.exact|not)),withheld:$t.withheld,base_withheld:$p.withheld,
   false_before:$p.ret.false_claim,false_after:$t.ret.false_claim,base_phase:firstphase($p),phase:firstphase($t),
   source_error:$t.ret.physical,was:$p.ret.wrong,now:$t.ret.wrong,
   want:tag($voc;$t.ret.wrong.want),got:tag($voc;$t.ret.wrong.got),prior_got:tag($voc;$p.ret.wrong.got),
   question:$w.question,context:$w.context,text:$or[$t.id].reply_text}] as $x|
def totals:{n:length,present:n(.present),recovered:n(.recover),lost_span:n(.lost_span),new_exact:n(.new_exact),lost_exact:n(.lost_exact),
 cleared_false:n(.false_before and (.false_after|not)),introduced_false:n((.false_before|not) and .false_after),
 baseline_phase:dist(.base_phase),candidate_phase:dist(.phase)};
{overall:($x|totals),
 by_family:($x|group_by(.conditions.family)|map({family:.[0].conditions.family,counts:totals})),
 by_stance:($x|group_by([.conditions.control,.conditions.stance])|map({control:.[0].conditions.control,stance:.[0].conditions.stance,counts:totals})),
 pair_consistency:($x|group_by(.pair)|map({control:(if .[0].conditions.family=="familiar" then "familiar_positive_and_missing" else .[0].conditions.control end),family:.[0].conditions.family,n:length,
   all_correct_span:all(.[];if .present then .original else .withheld end), all_correct_reply:all(.[];if .present then .exact else .withheld end)})|
   group_by([.control,.family])|map({control:.[0].control,family:.[0].family,groups:length,
   all_correct_span:n(.all_correct_span),all_correct_reply:n(.all_correct_reply)})),
 first_wrong:($x|map(select(.present and (.exact|not)))|dist({i:.now.i,want,got})),
 samples:($x|group_by([.conditions.family,.conditions.control,.conditions.stance,.recover,.lost_span,.false_after,.phase])|map(.[0])),
 removed_false_examples:($x|map(select(.false_before and (.false_after|not)))|.[:4])}
