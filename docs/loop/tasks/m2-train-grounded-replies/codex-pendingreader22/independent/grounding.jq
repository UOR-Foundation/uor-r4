def examples: map({cell:(first|{variant,repeat_wording,owed,status}),cases:length,example:first});
def terminal_cases:
  [.[]|.arms.correct[-1] as $p|select($p.wrong!=null)|
   {id,owed,order,terminal_action,bounds,wrong:$p.wrong,branch:$p.pending.opportunity.branch,
    gate:$p.pending.opportunity,repeat_period:$p.pending.repeated_period,terminal:$p.pending.terminal,
    exhaustion:$p.exhaustion,last:($p.last_step|{index,emitted,action,source,cursor,incoming_cursor,lookup_cursor,form})}];
{
  novel_abstentions:([.[]|.arms.reader[-1] as $p|
    select($p.pending.reader_inference.bit==null)|
    {id,owed,variant,repeat_wording,status:$p.pending.reader_inference.status,words:$p.pending.reader_text,
     branch:$p.pending.opportunity.branch,wrong:$p.wrong,
     fallback_matches_native:($p.reply==.arms.native[-1].reply)}]|
    group_by([.repeat_wording,.owed])|examples),
  reader_first_errors:([.[]|.arms.reader[-1] as $p|select($p.wrong!=null)|
    {gate:$p.opportunity.index,wrong:$p.wrong}]|
    group_by(.wrong[2]==null)|
    map({offsets:(map(.wrong[0])|unique),cases:length,
         missing_token:(first.wrong[2]==null),at_gate:([.[]|select(.wrong[0]==.gate)]|length)})),
  correct_bit_residuals:(terminal_cases|group_by(.owed)|
    map({owed:first.owed,cases:length,offsets:(map(.wrong[0])|unique),
         wrong_token_pairs:(map(.wrong[1:])|unique),
         all_home_first_append_home:all(.[];.order=="home_first" and .terminal_action=="home"),
         release_then_cursor_exhaustion:all(.[];.last.emitted==617 and .last.source==null
           and .exhaustion.index==.wrong[0] and .last.index+1==.exhaustion.index
           and .exhaustion.incoming_cursor==null and .exhaustion.lookup_cursor==null),
         example:first})),
  repaired:([.[]|select((.arms.native[-1].branch_ok|not) and .arms.reader[-1].branch_ok)]|
    {cases:length,exact:([.[]|select(.arms.reader[-1].exact_physical)]|length),
     later_exhaustion:([.[]|select(.arms.reader[-1].wrong[2]==null and .arms.reader[-1].wrong!=null)]|length)})
}
