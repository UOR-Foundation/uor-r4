def n(test): map(select(test)) | length;
def classes(f): group_by(f) | map({value:(.[0] | f), rows:length});
def arm($name;$phase): .arms[$name][$phase];
def exact($name;$phase): arm($name;$phase).exact_physical;
def consumed($name;$phase): arm($name;$phase).evidence.consumption.consumed_bit;
def bound_correct($name;$phase): .owed as $owed | consumed($name;$phase) == $owed;

def counts($name;$phase):
  {rows:length,
   selected_clause:n(arm($name;$phase).evidence.start != null),
   gate_reached:n(arm($name;$phase).evidence.consumption != null),
   read_true:n(arm($name;$phase).evidence.bit == true),
   read_false:n(arm($name;$phase).evidence.bit == false),
   read_abstained:n(arm($name;$phase).evidence.bit == null),
   true_repeat:n(.owed and consumed($name;$phase) == true),
   false_repeat:n((.owed | not) and consumed($name;$phase) == true),
   true_omit:n((.owed | not) and consumed($name;$phase) == false),
   false_omit:n(.owed and consumed($name;$phase) == false),
   consumed_abstention:n(arm($name;$phase).evidence.consumption != null and consumed($name;$phase) == null),
   read_without_gate:n(arm($name;$phase).evidence.start != null and arm($name;$phase).evidence.consumption == null),
   correct_branch:n(arm($name;$phase).branch_ok),
   exact_tokens_eos:n(arm($name;$phase).exact),
   exact_physical_eos:n(exact($name;$phase)),
   physical_first_two:n(arm($name;$phase).first_two),
   eos:n(arm($name;$phase).terminal == "eos"),
   retried:n(.arms[$name] | length == 2),
   first_errors:classes(arm($name;$phase).wrong),
   abstention_status:([.[] | arm($name;$phase).evidence | select(.bit == null)] |
     classes({status,scope_status,job_status}))};

def movement($name;$phase):
  {rows:length,
   exact_gains:n((exact("native";$phase) | not) and exact($name;$phase)),
   exact_losses:n(exact("native";$phase) and (exact($name;$phase) | not)),
   branch_gains:n((arm("native";$phase).branch_ok | not) and arm($name;$phase).branch_ok),
   branch_losses:n(arm("native";$phase).branch_ok and (arm($name;$phase).branch_ok | not)),
   gained_correct_true:n(.owed and (bound_correct("native";$phase) | not) and bound_correct($name;$phase)),
   gained_correct_false:n((.owed | not) and (bound_correct("native";$phase) | not) and bound_correct($name;$phase)),
   lost_correct_true:n(.owed and bound_correct("native";$phase) and (bound_correct($name;$phase) | not)),
   lost_correct_false:n((.owed | not) and bound_correct("native";$phase) and (bound_correct($name;$phase) | not)),
   bit_transitions:classes([.owed,consumed("native";$phase),consumed($name;$phase)]),
   changed_gate_tokens:([.[] | select(arm("native";$phase).first_after_gate != arm($name;$phase).first_after_gate)] |
     classes([arm($name;$phase).gate_offset,arm($name;$phase).gate_expected,
       arm("native";$phase).first_after_gate,arm($name;$phase).first_after_gate])),
   moved_first_error:([.[] | select(arm("native";$phase).wrong != arm($name;$phase).wrong)] |
     classes([arm("native";$phase).wrong,arm($name;$phase).wrong]))};

def by_pair($field;$axis;$name;$phase):
  group_by(.[$field]) |
  map(sort_by(.[$axis]) | {
    exact:[.[] | exact($name;$phase)],
    correct_bit:[.[] | bound_correct($name;$phase)],
    correct_branch:[.[] | arm($name;$phase).branch_ok],
    changed_gate:[.[] | arm("native";$phase).first_after_gate != arm($name;$phase).first_after_gate]}) |
  {pairs:length, both_exact:n(.exact == [true,true]),
   both_bits_correct:n(.correct_bit == [true,true]), both_branches_correct:n(.correct_branch == [true,true]),
   outcomes:classes(.)};

["native","correct","neutral"] as $names |
{ordinary:{rows:length,eos:n(.ordinary_eos),exact:n(.ordinary_exact)},
 phases:[(0,-1) as $phase |
   {phase:(if $phase == 0 then "initial" else "returned" end),
    arms:[$names[] as $name | {arm:$name,total:counts($name;$phase),
      by_location:(group_by(.location)|map({location:.[0].location,metrics:counts($name;$phase)})),
      by_wording:(group_by([.location,.repeat_wording,.scope_wording,.job_wording]) |
        map({location:.[0].location,family:.[0].repeat_wording,scope:.[0].scope_wording,
             job:.[0].job_wording,metrics:counts($name;$phase)})),
      location_pairs:by_pair("location_pair";"location";$name;$phase),
      opposite_intent_pairs:by_pair("repeat_pair";"owed";$name;$phase),
      by_order_terminal:(group_by([.order,.terminal_action]) |
        map({order:.[0].order,terminal:.[0].terminal_action,metrics:counts($name;$phase)}))}],
    vs_native:[$names[1:][] as $name | {arm:$name,total:movement($name;$phase),
      by_location:(group_by(.location)|map({location:.[0].location,metrics:movement($name;$phase)}))}],
    controls:{neutral_non_null_read:n(arm("neutral";$phase).evidence.bit != null),
      neutral_non_null_consumed:n(consumed("neutral";$phase) != null),
      same_bit_on_correct_and_neutral:n(consumed("correct";$phase) != null and
        consumed("neutral";$phase) == consumed("correct";$phase)),
      same_branch_token_on_correct_and_neutral:n(arm("correct";$phase).first_after_gate == arm("neutral";$phase).first_after_gate),
      same_reply_on_correct_and_neutral:n(arm("correct";$phase).reply == arm("neutral";$phase).reply),
      aligned_selected_equal:n(arm("native";$phase).evidence ==
        arm((if .location == "early" then "neutral" else "correct" end);$phase).evidence)}}]}
