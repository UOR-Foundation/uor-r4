def arm($name):
  .[$name][0] as $first | .[$name][-1] as $last |
  {first:{exact:$first.exact,terminal:$first.terminal,target:$first.target,next:$first.next,
    wrong:$first.first_wrong,unresolved:$first.first_unresolved,discarded:$first.discarded},
   retained:{exact:$last.exact,terminal:$last.terminal,wrong:$last.first_wrong,event_status:$last.event.status}};
def cause:
  {wrong_relative:(if .first.wrong.index!=null and .first.target.index!=null then
    .first.wrong.index-.first.target.index else null end),
   wrong_kind:(if .first.wrong==null then "exact"
       elif .first.wrong.actual!=null then "emitted"
       elif .first.wrong.decision.step!=null then "exhaustion"
       else "no_step" end),
   next_incoming:.first.next.step.incoming_cursor,next_lookup_role:.first.next.lookup_role,
   next_selected_role:.first.next.source_role,next_selected_entry:.first.next.step.entry,
   first_terminal:.first.terminal,retained_terminal:.retained.terminal,retained_wrong:.retained.wrong.index,
   first_unresolved_form:.first.unresolved.form,
   first_unresolved_relative:(if .first.unresolved.index!=null and .first.target.index!=null then
     .first.unresolved.index-.first.target.index else null end)};
def grouped:
  group_by([.ending,.intent,.eligible,(.native|cause),(.advance|cause)]) |
  map({count:length,example:.[0]});
map(map(.+{native:arm("native"),advance:arm("advance")})) |
{fixed_nothing:(.[0]|grouped),fixed_home:(.[1]|grouped),
 matched:(([.[0][]|select(.intent=="stop")]+[.[1][]|select(.intent=="continue")])|grouped)}
