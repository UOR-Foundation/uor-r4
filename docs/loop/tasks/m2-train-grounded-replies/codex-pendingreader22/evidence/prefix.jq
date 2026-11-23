map(. as $r|{id,prompt,attempts:[.baseline.passes[]|. as $p|.role_handoff.pending_action as $t|
 {lane:.empty_read,opportunity:($t.opportunity|if .==null then null else del(.branch) end),
  reader:$t.reader_inference,native:$t.bit,inference:$t.inference,intervention:$t.intervention,branch:$t.opportunity.branch,first_role,
  full_steps:.steps,prefix:(if $t.opportunity.index==null then .steps else .steps[:$t.opportunity.index] end),
  first_after:(if $t.opportunity.index==null then null else .steps[$t.opportunity.index].emitted end),
  terminal_input:{feature:.instruction_carry.feature,state:.instruction_carry.written_state},
  actual_period:(if $t.opportunity.index==null then null else .steps[$t.opportunity.index-1]|{index,emitted,source} end)}]})|INDEX(.id)
