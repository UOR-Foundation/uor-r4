# Input is a sealed stock-joined grade from grade.sh.
def counts:
  {pairs:length,
   both_correct:map(select(.true_stop_exact and .continuation_first_match))|length,
   correct_stop_and_non_special_continuation:map(select(.true_stop_exact and .continuation_elected_id>1))|length,
   different_elections:map(select(.release_elected_id!=.continuation_elected_id))|length,
   continuation_exact_id:map(select(.continuation_first_match))|length,
   early_eos_on_continuation:map(select(.continuation_first_kind=="early_eos"))|length};
.verdicts
| map(select(.control_kind!="diagnostic_sham"))
| {all:counts,by_origin:(group_by(.control_kind)|map({key:.[0].control_kind,value:counts})|from_entries)}
