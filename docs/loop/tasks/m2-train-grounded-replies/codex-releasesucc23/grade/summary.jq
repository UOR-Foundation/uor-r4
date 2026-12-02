include "tuple";

def num($test): [.[]|select($test)]|length;
def tally:
  {rows:length,
   determinate:num(.determinate), exact:num(.attempt.first_physical_exact==true),
   exact_text:num(.attempt.exact==true), eos:num(.attempt.terminal=="eos"),
   release_reached:num(.attempt.authenticated), veto:num(.attempt.release.veto==true),
   veto_displaced:num(.attempt.release.veto_displaced==true),
   veto_reselected_address:num(.attempt.release.veto_reselected_address==true),
   veto_retained_token:num(.attempt.release.veto_retained_token==true),
   destination:num(.attempt.release.applied_destination==true),
   wrong_foil_rejected:num(.attempt.release.foil_rejected==true),
   retries:num(.attempt.retry), extra_job:num(.attempt.extra_sourced_job),
   paired_prefixes:num(.attempt.retained_prefix==true),
   exact_gain:num(.compare.exact_gain==true),exact_loss:num(.compare.exact_loss==true),
   release_corrected:num(.compare.release_corrected==true),
   release_regressed:num(.compare.release_regressed==true),
   destination_status:(map(.attempt.release.receipt.destination.status//"no_receipt")|
     group_by(.)|map({status:first,rows:length})),
   first_wrong:(map(select(.attempt.first_wrong!=null)|.attempt.first_wrong)|
     group_by(.)|map({witness:first,rows:length})),
   first_bad_source:(map(select(.attempt.first_wrong_copy_address!=null)|.attempt.first_wrong_copy_address|
     {index,token})|group_by(.)|map({witness:first,rows:length}))};
def rows($cases;$arm;$stage):
  [$cases[]|. + {attempt:(if $stage=="initial" then .arms[$arm][0] else .arms[$arm][-1] end),
     compare:.compare[$arm][$stage],retried:(.arms[$arm]|length==2)} | del(.arms)];
def summarize($cases;$arm;$stage):
  rows($cases;$arm;$stage) as $rows |
  ($rows|tally) + {
    by_baseline_initial:($rows|group_by(.baseline_initial)|
      map({class:.[0].baseline_initial,counts:tally})),
    by_baseline_returned:($rows|group_by(.baseline_returned)|
      map({class:.[0].baseline_returned,counts:tally})),
    by_decision:($rows|group_by([.attempt.release.decision,.terminal_action,.retried])|
      map({decision:.[0].attempt.release.decision,terminal:.[0].terminal_action,retried:.[0].retried,counts:tally})),
    preserved_successor:($rows|map(select(.preserved_successor))|tally)};
.cases as $cases |
{
  rows, controls:(.controls|map_values({rows:length,example:first})),
  ordinary:{eos:($cases|num(.ordinary_eos)),exact:($cases|num(.ordinary_exact))},
  initial:([arm_names[] as $arm|{key:$arm,value:summarize($cases;$arm;"initial")}]|from_entries),
  returned:([arm_names[] as $arm|{key:$arm,value:summarize($cases;$arm;"returned")}]|from_entries),
  retry_changes:([arm_names[] as $arm|{key:$arm,value:($cases|
       {introduced:num(.compare[$arm].introduced_retry),avoided:num(.compare[$arm].avoided_retry)})}]|from_entries)
}
