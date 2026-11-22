def arms:"source","defer","both","wrong","early";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def summary:
 {n:length,plans:(map(.order_of_actions)|hist),statuses:(map(.status)|hist),selected:(map(.selected)|hist),
  copy_requests:n(.requested!="stop"),selected_requested:n(.requested!="stop" and .selected==.requested),
  active_source_requested:n(.requested!="stop" and .effective==.requested),
  ordinal_witnesses:n(.ordinal and .native!=null and .reversed!=null),
  ordinal_address_swaps:n(.ordinal and .native!=null and .reversed!=null and .native.first_source!=.reversed.first_source),
  role_witnesses:n((.ordinal|not) and .native!=null and .reversed!=null),
  role_address_stable:n((.ordinal|not) and .native!=null and .reversed!=null and .native==.reversed),
  queued:n(.queued!=null),released:n(.released!=null),finish_consumed:n(.consumed!=null),
  release_eos:n(.released!=null and .consumed==.released.index+1 and .terminal=="eos" and .terminal_index==.consumed),
  selected_job_bad_opener:n(.effective=="job" and .opener==617 and .status=="opener_mismatch"),
  refs:(map([.reference,.selected,.effective,.status])|hist)};
map(. as $r|[arms as $a|.arms[$a][-1] as $p|$p.finish as $t|
 {arm:$a,id,pair:.order_pair,order,ending,wording,requested:.fourth,reference:$t.plan.copy.reference,
  order_of_actions:$t.plan.order,ordinal:($t.plan.copy.reference=="first" or $t.plan.copy.reference=="second"),
  status:$t.status,selected:$t.selected.role,effective:$t.effective.role,native:$t.operator_only.native_resolved,reversed:$t.operator_only.reversed_resolved,
  queued:$t.finish_queued_at,released:$t.release,consumed:$t.finish_consumed_at,opener:$t.restore_token,
  terminal:$p.terminal,terminal_index:$p.terminal_index,exact:$p.exact,wrong:$p.wrong}])|add|
 {overall:(group_by(.arm)|map({arm:first.arm}+summary)),
  wordings:(map(select(.arm=="both"))|group_by([.order,.wording])|map({order:first.order,wording:first.wording}+summary))}
