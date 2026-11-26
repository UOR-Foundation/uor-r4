include "raw";

.turns[1] as $turn |
require($turn.role_action_trace.bound_instruction.release_reached and
    $turn.role_action_trace.bound_instruction.fields.pending=="stop";
    "fixture requires an actual sealed stop after third copy") |
($turn | .stop="reader_exhausted" |
  .role_action_trace |= (.stop="reader_exhausted" | .steps=.steps[0:-1] |
    .bound_instruction |= (.fields=null | .pending=null |
      .release_status="unresolved_action" | .released_route=null)) |
  .reply_ids=[.role_action_trace.steps[].words[3]]) as $withheld |
($withheld | lanes(.)) as $accepted |
(try ($withheld | .role_action_trace.steps += [$turn.role_action_trace.steps[-1]] |
  .reply_ids += [1] | lanes(.) | false) catch true) as $blocked |
require($accepted.returned.stop=="reader_exhausted" and $blocked;
    "pending abstention may end at verified release but cannot add a token") |
{unresolved_pending_keeps_prefix:true,rejects_token_after_withhold:true}
