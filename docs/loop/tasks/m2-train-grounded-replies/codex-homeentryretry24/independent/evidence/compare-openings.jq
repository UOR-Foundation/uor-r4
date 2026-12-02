def diff($a;$b):
  {same_ids:($a.ids==$b.ids),same_close:($a.stop==$b.stop),conditional_exact:$a.exact,revised_exact:$b.exact,
   conditional_wrong:($a.first_wrong|if .==null then null else {offset,expected,actual,expected_piece,actual_piece} end),
   revised_wrong:($b.first_wrong|if .==null then null else {offset,expected,actual,expected_piece,actual_piece} end)};
def counts($pass): [.[].comparisons[$pass]] as $all |
  {same_ids:([$all[]|select(.same_ids)]|length),same_termination:([$all[]|select(.same_close)]|length),
   gained_exact:([$all[]|select(.revised_exact and (.conditional_exact|not))]|length),
   lost_exact:([$all[]|select(.conditional_exact and (.revised_exact|not))]|length),
   later_first_error:([$all[]|select(.conditional_wrong!=null and .revised_wrong!=null and .revised_wrong.offset>.conditional_wrong.offset)]|length),
   earlier_first_error:([$all[]|select(.conditional_wrong!=null and .revised_wrong!=null and .revised_wrong.offset<.conditional_wrong.offset)]|length)};
($prior[0]|INDEX(.id)) as $old |
if (map(.id)|sort)!=($old|keys|sort) then error("conditional and revised IDs differ") else . end |
map(. as $x|$old[.id] as $before|
  if .expected!=$before.expected or .grade.earlier_reply!=$before.grade.earlier_reply
    or .grade.earlier_stop!=$before.grade.earlier_stop then error("inputs or actual histories changed") else . end |
  {id,pair,horizon,completion,wording,order,comparisons:{first:diff($before.grade.first;$x.grade.first),
    returned:diff($before.grade.returned;$x.grade.returned)}}) |
{issued:length,first:counts("first"),returned:counts("returned"),
 changed:[.[]|select((.comparisons.first.same_ids and .comparisons.returned.same_ids)|not)]}
