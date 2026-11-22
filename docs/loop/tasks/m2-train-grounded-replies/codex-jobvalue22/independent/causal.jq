def summary($arm):
  . as $r | .[$arm][0] as $first | .[$arm][-1] as $last |
  {id,intent,ending,pair,arm:$arm,
   first_token_difference:(first(range(0;([($first.reply|length),($r.native[0].reply|length)]|max)) as $i |
     select($first.reply[$i]!=$r.native[0].reply[$i]) | $i)//null),
   first:{passes:($r[$arm]|length),terminal:$first.terminal,exact:$first.exact,
     target:$first.boundary.observed_index,status:$first.boundary.outcome,
     source:$first.value.source_role,next:$first.next.source_role,
     first_wrong:$first.first_wrong.index,
     wrong_relative:(if $first.first_wrong!=null and $first.boundary.observed_index!=null
       then $first.first_wrong.index-$first.boundary.observed_index else null end),
     omitted:($first.first_wrong!=null and $first.first_wrong.actual==null),
     unresolved:$first.first_unresolved,
     unresolved_relative:(if $first.first_unresolved!=null and $first.boundary.observed_index!=null
       then $first.first_unresolved.index-$first.boundary.observed_index else null end)},
   retained:{terminal:$last.terminal,exact:$last.exact,status:$last.boundary.outcome,
     first_wrong:$last.first_wrong.index,source:$last.value.source_role},
   witness:{roles:$r.roles,first:{is:$first.is,target:$first.boundary,value:$first.value,
     next:$first.next,first_wrong:$first.first_wrong},
     retained:{target:$last.boundary,first_wrong:$last.first_wrong}}};
def by_cause:
  group_by([.arm,.intent,.first.status,.first.source,.first.next,.first.wrong_relative,
    .first.omitted,.first.terminal,.first.unresolved_relative,.first.unresolved.form,
    .first.unresolved.dependency.kind,.first.unresolved.dependency.failure,.first.passes,.retained.status,.retained.terminal,.retained.exact]) |
  map({n:length,example:.[0]});
def compare:
  . as $rows |

  reduce ["native","assistant","user"][] as $arm ({};
    .[$arm] = {
      causes:([$rows[]|summary($arm)]|by_cause),
      transitions:([$rows[] | . as $r |
        [($r.native|length),($r[$arm]|length),$r.native[0].exact,$r[$arm][0].exact,
         $r.native[-1].exact,$r[$arm][-1].exact,$r.native[-1].terminal,$r[$arm][-1].terminal]] |
         group_by(.) | map({n:length,value:.[0]}))
    });
def same_token_read:
  [.[] | . as $row |
   ($row.assistant[0]) as $a | ($row.user[0]) as $u |
   select($a.boundary.outcome=="supplied" and $u.boundary.outcome=="supplied") |
   {id,intent,ending,
    same_token:($a.value.step.emitted==$u.value.step.emitted),
    different_source:($a.value.step.source!=$u.value.step.source),
    next_same_token:($a.next.step.emitted==$u.next.step.emitted),
    next_role:[$a.next.source_role,$u.next.source_role],
    first_exact:[$a.exact,$u.exact],
    retained_exact:[$row.assistant[-1].exact,$row.user[-1].exact],
    target:[$a.value.step,$u.value.step],next:[$a.next,$u.next]}] |
  group_by([.intent,.same_token,.different_source,.next_same_token,.next_role,.first_exact,.retained_exact]) |
  map({n:length,example:.[0]});
.[0] as $nothing | .[1] as $home |
{fixed_nothing:($nothing|compare),fixed_home:($home|compare),
 same_token_reads:{nothing:($nothing|same_token_read),home:($home|same_token_read)}}
