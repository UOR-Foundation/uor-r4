def n(filter): map(select(filter))|length;
def score:
  {rows:length,first_exact:n(.passes[0].exact),exact:n(.passes[-1].exact),
   first_eos:n(.passes[-1].terminal=="eos"), retry:n(.retried),
   expected_prefix:n(.passes[-1].reached_expected_prefix),row_witness:n(.passes[-1].rows_valid==true),
   before_branch_errors:n(.passes[-1].wrong!=null and .passes[-1].wrong.offset<.target_offset),
   branch_errors:n(.passes[-1].wrong!=null and .passes[-1].wrong.offset==.target_offset),
   after_branch_errors:n(.passes[-1].wrong!=null and .passes[-1].wrong.offset>.target_offset),
   lineage:n(. as $r|$r.fourth_role!=null and $r.passes[-1].actual_role==$r.fourth_role),
   lineage_and_eos:n(. as $r|$r.fourth_role!=null and $r.passes[-1].actual_role==$r.fourth_role and $r.passes[-1].copy_eos),
   deferred_eos:n(.passes[-1].deferred_eos),
   correct_deferred_eos:n(. as $r|$r.passes[-1].deferred_eos and $r.passes[-1].actual_role==$r.fourth_role),
   queued:n(.passes[-1].experiment.finish_queued_at!=null),
   physically_released:n(.passes[-1].experiment.release!=null),
   finish_consumed:n(.passes[-1].experiment.finish_consumed_at!=null),
   parsed_copy:n(.passes[-1].experiment.plan.copy!=null),
   parsed_finish:n(.passes[-1].experiment.plan.finish!=null),
   resolved_requested:n(. as $r|$r.fourth_role!=null and $r.passes[-1].experiment.selected.role==$r.fourth_role),
   ordinal_exchange:n(.passes[-1].experiment as $e |
     ($e.plan.copy.reference=="first" or $e.plan.copy.reference=="second") and
     ($e.operator_only.native_resolved!=null and $e.operator_only.reversed_resolved!=null) and
     ($e.operator_only.native_resolved!=$e.operator_only.reversed_resolved)),
   wrong_lineage:n(. as $r|$r.passes[-1].actual_role!=null and $r.passes[-1].actual_role!=$r.fourth_role),
   errors:(map(.passes[-1].wrong|select(.!=null))|group_by([.offset,.expected,.actual])|
      map(.[0]+{rows:length})),
   actual_branch_token:(map(.passes[-1].winner.token)|group_by(.)|map({token:.[0],rows:length})),
   physical_fourth_role:(map(.passes[-1].actual_role)|group_by(.)|map({role:.[0],rows:length})),
   control_status:(map(.passes[-1].experiment.status)|group_by(.)|map({status:.[0],rows:length}))};
group_by([.arm,.stratum]) |
map(. as $rows | {arm:.[0].arm,stratum:.[0].stratum} + ($rows|score) +
  {orders:($rows|group_by(.order)|map({order:.[0].order} + score)),
   cells:($rows|group_by([.order,.wording,.ending,.fourth_role])|
       map((.[0]|{order,wording,ending,fourth_role})+score)),
   order_pairs:($rows|group_by(.order_pair)|{
      total:length,both_exact:n(length==2 and all(.[];.passes[-1].exact)),
      job_first_only:n(length==2 and n(.passes[-1].exact)==1 and any(.[];.order=="job_first" and .passes[-1].exact)),
      home_first_only:n(length==2 and n(.passes[-1].exact)==1 and any(.[];.order=="home_first" and .passes[-1].exact))})}) as $scores |
{arms:$scores}
