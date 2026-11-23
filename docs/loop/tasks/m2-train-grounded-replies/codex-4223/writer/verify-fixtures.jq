def need($ok;$message): if $ok then . else error($message) end;
def empty_trace: {reply:[],steps:[],passes:[],empty_read_retry:null};
def receipt_fields:
    ["admitted_start","candidate","candidate_count","candidate_token","current_user",
     "proposed_start","proposed_token","same_token","source_verified","status"];
def physical($span;$pass):
    [$pass.steps[] | .source] as $sources |
    ([$span.value_start | range(.;$span.value_end+1)]) as $home |
    any(range(0;($sources|length)); . as $index | $sources[$index:$index+($home|length)]==$home);

.[0] as $relation | .[1] as $literal | .[2] as $oracle |
($witnesses[0] | INDEX(.id)) as $expected |
need(($relation | map(.id) | sort)==($expected | keys)
  and ($relation | map([.id,.prompt]))==($literal | map([.id,.prompt]));
  "finite identity or prompt mismatch")
| need(all($literal[]; .home_locator.status==$expected[.id].literal);
  "literal comparison differs from the fixture expectations")
| [$relation[] |
    . as $row | $expected[.id] as $w | .home_locator as $r |
    need(($r | keys)==receipt_fields and $r.status==$w.status
      and $r.current_user==$w.current_user and $r.candidate_count==$w.count
      and $r.candidate==$w.candidate and $r.candidate_token==$w.candidate_token;
      "unexpected source receipt on "+.id) |
    if $r.status=="accepted" then
      need($r.proposed_start==$w.candidate.value_start and $r.admitted_start==$r.proposed_start
        and $r.source_verified and $r.proposed_token==$w.candidate_token
        and $r.same_token and (.baseline.passes | length)>0;
        "unexpected admission on "+.id)
    else
      need($r.admitted_start==null and $r.proposed_start==null and $r.proposed_token==null
        and ($r.same_token | not) and ($r.source_verified | not) and .baseline==empty_trace;
        "abstained row emitted a pass, proposed or admitted an address on "+.id)
    end] as $checked
| need([$checked[] | select(.home_locator.status=="accepted") | del(.home_locator)]==$oracle;
  "accepted relation traces differ from independent supplied oracle")
| [$checked[] | select(.home_locator.status=="accepted") |
    . as $row | .home_locator.candidate as $span |
    {id, span:$span, passes:(.baseline.passes|length), returned_eos:(.baseline.reply[-1]==1),
     initial_home_physical:physical($span;.baseline.passes[0]),
     final_home_physical:physical($span;(.baseline | {steps})),
     home_value_statuses:[.baseline.passes[].role_handoff.pending_action.home_value.status]}]
    as $admitted
| need($admitted[0].id=="finite-canonical" and $admitted[0].initial_home_physical
  and ($admitted | INDEX(.id))["finite-possessive"].span.value_start!=$admitted[0].span.value_start;
  "fixture failed to expose a changed home address with a working canonical control")
| {cases:($checked|length),relation_matches_supplied_without_receipt:true,
   statuses:[$checked[]|{id,status:.home_locator.status}],
   admitted:$admitted}
