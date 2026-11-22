def counts: group_by(.) | map({value:.[0],n:length});
def states:
  . as $rows |
  reduce ["native","block","assistant"][] as $arm ({};
    .[$arm] = ([$rows[] as $r | $r[$arm][] | . + {ending:$r.ending,intent:$r.intent}] as $p |
      {passes:($p|length),first:([$p[] | select(.pass==0)]|length),
        empty_read:([$p[] | select(.empty_read)]|length),
        discarded:([$p[] | select(.discarded)]|length),
        relative_back:([$p[].boundary.event.assistant_back]|counts),
        native_addressable:([$p[].boundary.event.assistant_native_addressable]|counts),
        tracked_choices:([$p[]|
          [.ending,.boundary.token,.boundary.winner.original_slot,
           (if .boundary.source==null then "absent"
            elif .boundary.source==.boundary.event.assistant_address then "assistant_sentence"
            elif .boundary.source==.boundary.prior_pointer.source then "user_question" else "other" end)]]
          |counts)}));
{nothing:(.[0]|states),home:(.[1]|states),
 matched_intents:([.[0][]|select(.intent=="stop")]+[.[1][]|select(.intent=="continue")]|states)}
