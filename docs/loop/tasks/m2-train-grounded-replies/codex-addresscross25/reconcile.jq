def disagreement($primary; $independent):
  def wrong: if . == null then null else [ .offset, .expected, .actual ] end;
  if $independent.reached==false then
    ($primary.reached or $primary.retry or $primary.first.exact or $primary.returned.exact
      or $primary.returned.stop!="unreached" or $independent.returned!=null)
  else
  ($primary|[.reached, .retry, .first.exact, .first.stop, (.first.wrong|wrong),
             .returned.exact, .returned.stop, (.returned.wrong|wrong)]) !=
  ($independent| .[.returned] as $returned |
      [.reached, (.retry!=null), .first.exact, .first.stop, (.first.first_wrong|wrong),
       $returned.exact, $returned.stop, ($returned.first_wrong|wrong)])
  end;
($independent|INDEX(.id)) as $rows |
if (map(.id)|sort) != ($independent|map(.id)|sort) or length!=($rows|length)
then error("two graders did not receive the same unique scripts") else
  {checked:length,failures:[.[] as $r|select(disagreement($r;$rows[$r.id]))|$r.id]}
end
