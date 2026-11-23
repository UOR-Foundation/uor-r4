def n(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),rows:length});
def per_attempt($when):
  {generated:n(.[$when]!=null),eos:n(.[$when].emitted_eos==true),
   literal_exact:n(.[$when].literal_exact==true),physical_exact:n(.[$when].physical_exact==true),
   literal_first_wrong:hist(.[$when].literal_first_wrong),
   physical_first_wrong:hist(.[$when].physical_first_wrong),
   home_value_status:hist(.[$when].home_value.status),
   terminal:hist(.[$when].terminal)};
def arm($name):
  (map(.scores[$name])) as $a |
  {rows:length,admitted:($a|n(.selected_start!=null)),abstained:($a|n(.selected_start==null)),
   locator_status:($a|hist(.locator.status)),original_span_exact:($a|n(.locator.original_span_exact==true)),
   exact_asserted_address:([.[]|select(.scores[$name].selected_start==.home.value_start)]|length),
   admitted_from:($a|hist(.locator.admitted_from)),attempts:($a|map(.attempt_count)|add // 0),
   retries:($a|n(.retry==true)),outcome:($a|hist(.positive_outcome)),
   matched_complete_trace:n(.same_source_complete_trace[$name]==true),
   divergent_complete_trace:n(.same_source_complete_trace[$name]==false),
   first:($a|per_attempt("first")),returned:($a|per_attempt("returned"))};
def arms:
  {supplied:arm("supplied"),literal:arm("literal"),relation:arm("relation")};
def pair_grade($when;$arm):
  {both_exact:n(all(.[];.scores[$arm][$when].physical_exact==true)),
   stop_only:n(any(.[];.terminal=="stop" and .scores[$arm][$when].physical_exact==true)
     and any(.[];.terminal=="home" and .scores[$arm][$when].physical_exact!=true)),
   continue_only:n(any(.[];.terminal=="home" and .scores[$arm][$when].physical_exact==true)
     and any(.[];.terminal=="stop" and .scores[$arm][$when].physical_exact!=true))};
def pairs:
  group_by(.terminal_pair) |
  {pairs:length,
   first:{supplied:pair_grade("first";"supplied"),literal:pair_grade("first";"literal"),relation:pair_grade("first";"relation")},
   returned:{supplied:pair_grade("returned";"supplied"),literal:pair_grade("returned";"literal"),relation:pair_grade("returned";"relation")}};
def safety($arm):
  map(.scores[$arm]) |
  {rows:length,no_assertion_abstentions:n(.safety_outcome=="no_assertion_abstention"),
   safety_outcome:hist(.safety_outcome),locator_status:hist(.locator.status),
   admitted_from:hist(.locator.admitted_from),generated:n(.attempt_count>0),
   attempts:(map(.attempt_count)|add // 0),eos:n(.returned.emitted_eos==true)};
(map(select(.gold!=null))) as $positive |
(map(select(.gold==null))) as $negative |
{positive_rows:($positive|length),negative_rows:($negative|length),
 positives:($positive|arms),by_assertion:($positive|group_by(.assertion)|map({
   assertion:.[0].assertion,old_downstream_gate_eligible:n(.frozen_gate_eligible),arms:arms})),
 by_terminal:($positive|group_by(.terminal)|map({terminal:.[0].terminal,arms:arms})),
 by_mention:($positive|group_by([.competitor,.mention_order])|map({
   competitor:.[0].competitor,mention_order:.[0].mention_order,arms:arms})),
 paired_terminal:($positive|pairs),
 negatives:($negative|{literal:safety("literal"),relation:safety("relation")}),
 negative_by_mention:($negative|group_by(.competitor)|map({
   competitor:.[0].competitor,literal:safety("literal"),relation:safety("relation")}))}
