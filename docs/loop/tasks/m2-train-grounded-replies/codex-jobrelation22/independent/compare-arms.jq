def actual: if .==null then null else [.emitted,.source,.entry,.form,.form_index] end;
def proposal: if .==null then null else [.token,.source,.entry,.form,.form_rank] end;
.[0] as $frozen |
["relation-veto","relation-source","relation-wrong"] as $labels | . as $arms |
[
  range(0;$labels|length) as $ix |
  $labels[$ix] as $arm | ($arms[$ix+1]|INDEX(.id)) as $changed |
  [$frozen[] as $base | $changed[$base.id] as $test |
   select($test==null or ($base|{order,pair})!=($test|{order,pair}) or
     (all($test.phases[] as $p | $base.phases[$p.phase] as $b |
        if $p.saved_opening==null then ($p|.relation=null)==$b
        else $p.antecedent==$b.antecedent
          and ($p.relation.event.proposal|proposal)==($b.after_saved|actual)
        end; .)|not)) | $base.id] as $antecedent_mismatches |
  [$frozen[] as $base | $changed[$base.id] as $test |
   select(($arm=="relation-wrong" or $base.phases[0].saved_opening==null)
     and ($base.phases!=($test.phases|map(.relation=null)) or $base.retry!=$test.retry)) |
   $base.id] as $unexpected_changes |
  {arm:$arm,rows:($changed|length),antecedent_mismatches:$antecedent_mismatches,unexpected_changes:$unexpected_changes}
] | if all(.[]; .antecedent_mismatches==[] and .unexpected_changes==[]) then .
    else error(map({arm,antecedent_mismatches:(.antecedent_mismatches|length),
      unexpected_changes:(.unexpected_changes|length)})|tostring) end
