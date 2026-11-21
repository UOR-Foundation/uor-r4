# See README.md for the historical fixture invocation.
include "common";

def audit_row($p; $g; $d):
  require($p.prompt == $d.prompt and $g.role == $d.role and $p.lexical.reply == $d.ordinary_reply
          and valid_gold($g.gold); "historical dispatch or grade mismatch \($p.id)") |
  reduce ("promoted", "current", "original") as $arm (.;
    validate_steps($d.prompt; $p[$arm]; "\($p.id)/\($arm)") |
    require($p[$arm].reply == $g[$arm].reply and score($p[$arm];$g.gold).first == $g[$arm].first;
            "historical score mismatch \($p.id)/\($arm)")) |
  score($p.promoted;$g.gold) as $baseline | score($p.current;$g.gold) as $current |
  $baseline.first as $i |
  [$p.current.interventions[] | select(.applied and (.discarded|not))] as $events |
  require($g.role != "home" or ($p.current == $p.promoted and $p.original == $p.promoted);
          "historical home changed \($p.id)") |
  reduce $events[] as $E (.;
    require($p.current.steps[$E.step].cursor == $E.from
            and $E.to == $E.from+1 and $p.current.steps[$E.step].source == $E.to;
            "historical applied source mismatch \($p.id)")) |
  {id:$p.id, role:$g.role, cohort:$g.cohort,
   promoted:$baseline, current:$current, original:score($p.original;$g.gold),
   sources:(if $i==null then null else
              [($p.current.steps[$i-1] | step_source(.)), ($p.current.steps[$i] | step_source(.)),
               ($p.current.steps[$i+1] | step_source(.))]
            end),
   repeated_11_12_11:($i!=null and $current.first==$i+1
       and [$p.current.steps[$i-1].source,$p.current.steps[$i].source,$p.current.steps[$i+1].source]==[11,12,11]
       and $p.promoted.steps[$i].source==11 and $p.promoted.steps[$i].cursor==11)};

only_document("grades"; $grades).rows as $rows |
only_document("dispatch"; $dispatch).rows as $inputs |
$predictions as $preds |
([$rows[]|select(.reached)|.id]|sort) as $ids |
require($ids == ([$inputs[].id]|sort) and $ids == ([$preds[].id]|sort)
        and ($ids|length)==($ids|unique|length); "historical reached identity mismatch") |
(INDEX($rows[]; .id)) as $grades_by_id | (INDEX($inputs[]; .id)) as $inputs_by_id |
[$preds[] as $p | audit_row($p; $grades_by_id[$p.id]; $inputs_by_id[$p.id])] as $results |
{attempted:($rows|length), reached:($ids|length),
 repeated_11_12_11:[$results[]|select(.repeated_11_12_11)|.id],
 rows:$results}
