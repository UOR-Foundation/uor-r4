def counts(f):
  group_by(f) | map({key:(.[0]|f),n:length});
def at($field; $offset): .[$field][$offset];
def attempt($field):
  {n:length,
   offsets:[range(0;3) as $offset |
     {offset:$offset, routes:counts(.original_is as $is | at($field;$offset) |
        {id,word,zone:.used.zone, winner, agreement,form,tail,
         original_is:([.fact_candidates[]?]|length>0),
         original_is_in_winning_row: (any(.winning_row[].slots[];
            .source==$is.address and .token==$is.id))})}]};
def normalized_role: .role | del(.question,.witnesses,.declaration);
def branch_state($attempt;$offset):
  at($attempt;$offset) | {id,row_kind,form_index,form,empty_pass,empty_row,tail,history,
     ahead,winner,used:.used.zone,cursor:.cursor.zone,agreement,
     event:.cursor_event.transition};
{n:length, order_groups:
  (group_by(.order) | map({order:.[0].order,first:attempt("first"),retry:attempt("retry")})),
 matched_orders:
  (group_by(.order_match) |
   if any(.[]; length!=2 or (map(.order)|sort)!=[0,1])
   then error("missing or duplicate matched declaration order")
   else map(sort_by(.order)) end |
   {n:length, different_role:(map(select((.[0]|normalized_role)!=(.[1]|normalized_role)))|length),
    different_question_ids:(map(select(.[0].question_ids!=.[1].question_ids))|length),
    different_earlier_reply:(map(select(.[0].earlier_reply_ids!=.[1].earlier_reply_ids))|length),
    comparisons:[["first","retry"][] as $phase |
      {phase:$phase, different_state:
       (map(. as $group |
         ([range(0;3) as $offset |
           select(($group[0]|branch_state($phase;$offset))!=
                  ($group[1]|branch_state($phase;$offset))) | $offset] | .[0])) |
        counts(.))}]})}
