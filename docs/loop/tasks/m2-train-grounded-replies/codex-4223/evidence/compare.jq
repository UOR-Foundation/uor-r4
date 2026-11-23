def n(pred): map(select(pred))|length;
def hist: group_by(.)|map({value:.[0],rows:length});
def measure($i):
 {rows:length,admitted:n(.admitted),retries:n(.retry),not_emitted:n((.passes|length)==0),
  literal:n(.passes[$i].exact),source_exact:n(.passes[$i].physical),
  original_home_through_period:n(.passes[$i].copied),
  literally_wrong:([.[]|.passes[$i].wrong|select(.!=null)[:3]]|hist),
  first_wrong_source:([.[]|.passes[$i].physical_wrong|select(.!=null)|[.[0],.[1],.[2],(.[4]==null)]]|hist)};
def report:
 {first:measure(0),returned:measure(-1),status:(map(.locator.status)|hist)};
(.|map(INDEX(.id))) as [$sup,$lit,$rel] | ($conditions[0]|INDEX(.id)) as $c |
[$sup[] as $s | $lit[$s.id] as $l | $rel[$s.id] as $r | $c[$s.id] as $t |
 if ($l==null or $r==null or $t==null) then error("missing matched row") else
 {id:$s.id,assertion:$t.assertion,competitor:$t.competitor,mention_order:$t.mention_order,
 terminal:$s.stop,pair:$t.terminal_pair,home:$s.home,home_end:$s.home_end,
 supplied:$s,literal:$l,relation:$r,
 same_span:($r.locator.candidate.value_start==$s.home and $r.locator.candidate.value_end==$s.home_end),
 same_admission:($r.locator.admitted_start==$s.home),prior_admission:($l.locator.admitted_start==$s.home)} end] as $rows |
def groupreport:
 {n:length,same_span:n(.same_span),same_admission:n(.same_admission),literal_admission:n(.prior_admission),
   supplied:(map(.supplied)|report),literal:(map(.literal)|report),relation:(map(.relation)|report),
   recovered_admission:n((.prior_admission|not) and .same_admission),
   recovered_eos:n((.literal.passes[-1].physical!=true) and .relation.passes[-1].physical),
   regressed_eos:n(.literal.passes[-1].physical and (.relation.passes[-1].physical!=true)),
   same_source_but_wrong:n(.same_admission and .relation.passes[-1].physical!=true),
   accepted_wrong_source:n(.relation.admitted and (.same_admission|not))};
{all:($rows|groupreport),
 by_assertion:($rows|group_by(.assertion)|map({assertion:.[0].assertion,report:groupreport})),
 by_terminal:($rows|group_by(.terminal)|map({terminal:.[0].terminal,report:groupreport})),
 by_competitor:($rows|group_by([.competitor,.mention_order])|map({competitor:.[0].competitor,order:.[0].mention_order,report:groupreport})),
 paired:($rows|group_by(.pair)|map(if length!=2 or (map(.terminal)|unique|length)!=2 then error("unmatched stop/continue") else
  {supplied:all(.[];.supplied.passes[-1].physical==true),literal:all(.[];.literal.passes[-1].physical==true),relation:all(.[];.relation.passes[-1].physical==true)} end)|
  {pairs:length,supplied:n(.supplied),literal:n(.literal),relation:n(.relation)})}
