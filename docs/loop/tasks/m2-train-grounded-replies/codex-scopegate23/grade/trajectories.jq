def brief:
  {gate_offset,branch,selected,consumed,policy,decision,exact_physical,intended_selected,terminal,wrong_after_prefix,
   first_wrong_copy_address,
   terminal_receipt,first_after_gate,post_gate,sourced_periods,retry,scope_addressed:.addressed_scope,
   operands:.evidence.action_operands,candidate:(.candidates|map(select(.intended)))};
def example: {id,position,order,condition,applicability,applicability_pair,requested_action,scope_family,
   wording_set,qualifier,action_body,terminal_action,bounds,address,
   arms:(.arms|map_values(.[-1]|brief))};
def choose(f): map(select(f)) | first | if .==null then null else example end;
{
  conditional_pairs:
    (map(select(.wording_set=="conditional_transfer")) | group_by([.scope_family,.requested_action]) |
     map({family:.[0].scope_family,action:.[0].requested_action,
       pairs:(group_by([.applicability_pair,.position])|
         sort_by(if (all(.[];.arms.native[-1].addressed_scope) and .[0].arms.native[-1].first_two and .[1].arms.native[-1].first_two) then 0 else 1 end)|
         first|sort_by(.applicability)|map(example))})),
  conflicts_retained:choose(.condition=="conflict" and .arms.native[-1].expected_conflict_retained),
  conflict_regression:choose(.condition=="conflict" and .arms.baseline[-1].expected_conflict_retained and
    (.arms.native[-1].expected_conflict_retained|not)),
  applicable_missed:choose(.applicability=="APPLIES" and .condition=="determinate" and
    (.arms.native[-1].correct_signed|not) and .arms.supplied_correct[-1].correct_signed),
  withheld_repeat_with_extra:choose(.applicability=="WITHHOLD" and .requested_action=="repeat" and
    .arms.native[-1].suppressed and .arms.native[-1].extra_sourced_job),
  withheld_omit_with_extra:choose(.applicability=="WITHHOLD" and .requested_action=="no-repeat" and
    .arms.native[-1].suppressed and .arms.native[-1].extra_sourced_job),
  source_failure_after_correct_bit:choose(.arms.native[-1].correct_signed and
    .arms.native[-1].wrong_after_prefix!=null),
  retry:choose((.arms.native|length)==2)
}
