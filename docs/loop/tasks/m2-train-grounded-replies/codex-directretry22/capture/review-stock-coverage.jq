INDEX($gold[0][]; .id) as $references |
INDEX($labels[0][]; .id) as $labels |
INDEX($packet[0].rows[]; .id) as $dispatch |
map(
  . as $span |
  $references[$span.id] as $ref |
  $labels[$span.id] as $label |
  $dispatch[$span.id] as $row |
  {
    id:$span.id, pair_id:$label.pair_id, ending:$label.ending,
    intent:$label.intent, wording:$label.wording,
    stock_exact:($row.ordinary_reply == $ref.gold),
    same_token_current_home_entry:($span.same_token_job_rivals | index($span.home_start) != null),
    different_current_home_successor:($span.home_tokens[1] != $span.job_tokens[1])
  }
) |
if length != 256 or (map(.id) | unique | length) != 256
then error("stock coverage row count") else . end |
{
  rows:length,
  physical_rivals:(map(select(.same_token_current_home_entry and .different_current_home_successor))|length),
  stock_exact:(map(select(.stock_exact))|length),
  stock_inexact:(map(select(.stock_exact|not))|length),
  by_ending_and_intent:(group_by([.ending,.intent])|map({
    ending:.[0].ending,intent:.[0].intent,rows:length,
    exact:(map(select(.stock_exact))|length),
    physical_rivals:(map(select(.same_token_current_home_entry and .different_current_home_successor))|length)
  }))
}
