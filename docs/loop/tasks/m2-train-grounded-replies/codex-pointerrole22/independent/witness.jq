def slim_step:
  if .==null then null else {index,action,kind,form,entry,emitted,source,incoming_cursor,lookup_cursor,raw} end;
def detail:
  if .==null then null else
    {index,source_role,lookup,misses,step:(.step|slim_step)}
  end;
def compare:
  . as $row |
  {
    ending,intent,id,pair,
    arms:[["native","block","assistant"][] as $arm |
      {mode:$arm, passes:[
        $row[$arm][] | {pass,discarded,terminal,exact,exhaustion,
          target:{
            winner:.boundary.winner,
            candidate_source:.boundary.prior_pointer.source,
            reply_source:.boundary.event.assistant_address,
            read:.boundary.step|slim_step},
          first_wrong:{offset:.first_wrong.offset,gold:.first_wrong.gold,actual:(.first_wrong.step|slim_step)},
          next:{gold:.next.gold,decision:(.next.decision|detail)},
          downstream:{offset:.downstream.offset,gold:.downstream.gold,
            previous:(.downstream.previous|slim_step),decision:(.downstream.decision|detail)}}]}]
  };
[.[0][]|select(.intent=="stop")] + [.[1][]|select(.intent=="continue")] |
group_by([.intent,.ending,.native[-1].exact,.block[-1].exact,.assistant[-1].exact]) |
map(sort_by([(.native[0].boundary.target),.pair]) | first | compare)
