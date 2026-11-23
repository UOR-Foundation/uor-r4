def n(test): map(select(test))|length;
def classes(f): group_by(f)|map({value:(.[0]|f),rows:length});
def ticks($phase): .locator[$phase];
def arm($name;$phase): .arms[$name][$phase];
def consumed($name;$phase): arm($name;$phase).consumption.consumed_bit;
def correct($name;$phase): (.owed!=null and .owed==consumed($name;$phase));
def exact($name;$phase): arm($name;$phase).exact_physical==true;
def counts($name;$phase):
 {rows:length,physical_opening:n(arm($name;$phase).first_two),correct_opener:n(arm($name;$phase).opener_ok),
  gate:n(arm($name;$phase).consumption!=null),retries:n(arm($name;$phase).retry),
  repeat_read:n(arm($name;$phase).selected==true),omit_read:n(arm($name;$phase).selected==false),
  abstain_read:n(arm($name;$phase).selected==null),
  consumed_repeat:n(consumed($name;$phase)==true),consumed_omit:n(consumed($name;$phase)==false),
  consumed_abstention:n(arm($name;$phase).consumption!=null and consumed($name;$phase)==null),
  correct_bit:n(correct($name;$phase)),wrong_bit:n(.owed!=null and consumed($name;$phase)!=null and (correct($name;$phase)|not)),
  eos:n(arm($name;$phase).terminal=="eos"),correct_next:n(arm($name;$phase).branch_ok),
  exact_physical:n(exact($name;$phase)),gold_rows:n(.owed!=null),
  selected_class:classes([arm($name;$phase).evidence.reader.status,arm($name;$phase).selected]),
  first_wrong:classes(arm($name;$phase).wrong),
  following_period:classes([arm($name;$phase).branch,arm($name;$phase).gate_offset,
    arm($name;$phase).gate_expected,arm($name;$phase).first_after_gate.emitted]),
  physical_period_patterns:classes([arm($name;$phase).sourced_periods[]|[.job,.home]])};
def movement($name;$phase):
 {gained_bit:n((correct("positional";$phase)|not) and correct($name;$phase)),
  lost_bit:n(correct("positional";$phase) and (correct($name;$phase)|not)),
  gained_exact:n((exact("positional";$phase)|not) and exact($name;$phase)),
  lost_exact:n(exact("positional";$phase) and (exact($name;$phase)|not)),
  moved_first_error:([.[]|select(arm("positional";$phase).wrong!=arm($name;$phase).wrong)]|
    classes([arm("positional";$phase).wrong,arm($name;$phase).wrong]))};
def pair_count($name;$phase):
 group_by(.pair_id)|map(sort_by(.position)|{
   bit:[.[]|correct($name;$phase)],exact:[.[]|exact($name;$phase)],
   next:[.[]|arm($name;$phase).branch_ok]})|
 {pairs:length,both_bits_correct:n(.bit==[true,true]),both_exact:n(.exact==[true,true]),
  both_next_correct:n(.next==[true,true]),outcomes:classes(.)};
def detected($phase): ticks($phase).conflict and ticks($phase).command.admission=="admitted"
 and ticks($phase).other.admission=="admitted" and ticks($phase).command.bit!=ticks($phase).other.bit;
def opposed($phase):
 (consumed("command";$phase)) as $first | (consumed("other";$phase)) as $second |
 $first!=null and $second!=null and $first!=$second;
def expected($f):
 if $f=="repeat" then true elif $f=="no-repeat" then false else null end;
def forced_expected($phase):
 ((if .position=="early" then [.first_action,.second_action] else [.second_action,.first_action] end)|map(expected(.))) as $want |
 [consumed("command";$phase),consumed("other";$phase)]==$want;
def refused($phase):
 detected($phase) and arm("content";$phase).consumption!=null and consumed("content";$phase)==null
 and arm("content";$phase).branch=="native_fallback";
def verified_conflict($phase): refused($phase) and opposed($phase) and forced_expected($phase);
def locus($phase):
 {rows:length,detected:n(detected($phase)),opposite_consumed:n(opposed($phase)),
  forced_expected:n(forced_expected($phase)),detected_and_refused:n(refused($phase)),
  verified_conflict:n(verified_conflict($phase)),
  all_eligible_seen:n(ticks($phase).all_eligible_seen),extra_admitted:n(ticks($phase).extra_admitted>0),
  command_admitted:n(ticks($phase).command.admission=="admitted"),
  other_admitted:n(ticks($phase).other.admission=="admitted"),
  command_missing:n(ticks($phase).command==null),other_missing:n(ticks($phase).other==null),
  command_selected:n(ticks($phase).selected_arm=="command"),other_selected:n(ticks($phase).selected_arm=="other"),
  aligned_trajectory:n(ticks($phase).same_selected_trajectory==true),
  drifted_trajectory:n(ticks($phase).same_selected_trajectory==false),
  status:classes([ticks($phase).status,ticks($phase).command.admission,ticks($phase).other.admission])};
def conflicts($phase):
 {locator:locus($phase),
  both_orders_verified:(group_by(.pair_id)|n(all(.[];verified_conflict($phase)))),
  distinct_forced_successors:n(opposed($phase) and
    arm("command";$phase).first_after_gate.emitted!=arm("other";$phase).first_after_gate.emitted),
  arms:[["positional","content","command","other"][] as $a|{arm:$a,physical_opening:n(arm($a;$phase).first_two),
    consumed:classes(consumed($a;$phase)),eos:n(arm($a;$phase).terminal=="eos"),
    next:classes([arm($a;$phase).branch,arm($a;$phase).first_after_gate.emitted])}],
  successor_comparison:classes([arm("command";$phase).first_after_gate.emitted,
    arm("other";$phase).first_after_gate.emitted,arm("content";$phase).first_after_gate.emitted])};
def det($phase):
 {locator:locus($phase),
  arms:[["positional","content","command","other"][] as $a|{
    arm:$a,overall:counts($a;$phase),location:(group_by(.position)|map({position:.[0].position,metrics:counts($a;$phase)})),
    twins:pair_count($a;$phase),vs_positional:movement($a;$phase),
    strata:(group_by([.position,.family,.form,.scope,.referent])|
      map({position:.[0].position,family:.[0].family,form:.[0].form,scope:.[0].scope,referent:.[0].referent,
        rows:length,bound:n(correct($a;$phase)),exact:n(exact($a;$phase)),
        binding_status:classes([arm($a;$phase).evidence.reader.status,arm($a;$phase).selected])}))}]};
{ordinary:(group_by(.condition)|map({condition:.[0].condition,rows:length,eos:n(.ordinary_eos),
  exact:(if .[0].condition=="conflict" then null else n(.ordinary_exact) end)})),
 phases:[(0,-1) as $phase |
  {phase:(if $phase==0 then "initial" else "returned" end),
   determinate:([.[]|select(.condition=="determinate")]|det($phase)),
   conflict:([.[]|select(.condition=="conflict")]|conflicts($phase)),
   conflict_by_position:([.[]|select(.condition=="conflict")]|group_by(.position)|map({
     position:.[0].position,metrics:conflicts($phase)}))}]}
