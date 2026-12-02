def hist:group_by(.)|map({value:.[0],n:length});
def classify($p;$addr):
 if $addr==null then "none" elif $addr==$p.expected_user_address then "user_v0"
 elif $addr==$p.expected_user_address+1 then "user_v1" elif $addr==$p.expected_user_address+2 then "user_v2"
 elif $addr==$p.expected_assistant_address+1 then "assistant_v1" elif $addr==$p.expected_assistant_address+2 then "assistant_v2"
 else "other" end;
group_by(.ending)|map({ending:.[0].ending,arms:[("native","advance") as $a|(0,-1) as $s|
 {arm:$a,pass:(if $s==0 then "first" else "returned" end),
  selections:([.[]|.[$a][$s] as $p |
   if $p.decision_index==null then {boundary:"absent"} else
   {entry:classify($p;$p.value.source),target:classify($p;$p.target.source),target_entry:$p.target.entry,
    target_correct:($p.expected_second==$p.target.emitted),
    next_cursor:classify($p;$p.next_lookup.step.incoming_cursor),next_source:classify($p;$p.next_lookup.step.source),
    next_entry:$p.next_lookup.step.entry,terminal:$p.terminal,
    wrong_from_target:(if $p.first_wrong==null then null else $p.first_wrong.index-$p.decision_index end)} end]|hist),
  retried:([.[]|.[$a]|[length,.[0].before_retry.form,.[0].before_retry.reason,.[0].exact,.[-1].exact]]|hist)}]})
