include "score";

def demand($v; $name): if $v then .[$name]=$v else error("fixture failed: "+$name) end;
def synthetic_lane($target; $base):
  [range(0;($target.expected|length)) as $i | {token:$target.expected[$i],source:null}] as $open |
  (reduce $target.units[] as $unit ($open;
    ($unit.output_start+($unit.opener|length)) as $out |
    ($base+$unit.source_start) as $src |
    ($base+$unit.source_period) as $period |
    reduce range(0;($unit.body|length)) as $j (.;
      .[$out+$j]+= {kind:(if $j==0 then 2 else 4 end),source:($src+$j),period:$period,
        next:(if $src+$j==$period then null else $src+$j+1 end),
        active_period:(if $src+$j==$period then null else $period end)}))) as $read |
  {ids:$target.expected,stop:"eos",steps:($read|length),read:$read};
$reference[0] as $rows |
first($rows[] | select(.admission=="take" and
    .effective_grounded.nominal.units[0].rival_offset!=null)) as $positive |
(($positive.stock.earlier.prompt|length)+($positive.stock.earlier.ids|length)) as $base |
$positive.stock.prompt as $tape |
grounded_target($positive;"nominal") as $target |
synthetic_lane($target;$base) as $correct |
$target.units[0] as $unit |
($unit.output_start+($unit.opener|length)) as $start |
($correct | .read[$start].source=$base+$unit.rival_offset) as $equal_id_rival |
($correct | .ids=(.ids[:4]+[1]) | .read=.read[:4] | .steps=5) as $early |
first($rows[] | select(.admission=="defer" and .stock.stop=="max_tokens")) as $negative |
stock_target($negative) as $cap_target |
{ids:$cap_target.expected,stop:"max_tokens",steps:48,read:[]} as $cap |
score($target;$correct;$tape;$base;true) as $right |
score($target;$equal_id_rival;$tape;$base;true) as $wrong_source |
score($target;$early;$tape;$base;true) as $early_result |
score($cap_target;$cap;$negative.stock.prompt;0;true) as $capped |
{} |
demand($right.exact_through_eos and $right.original_source_exact_through_eos and
       $right.boundary.verified_third;"positive_original_copy_and_eos") |
demand($wrong_source.exact_through_eos and ($wrong_source.original_source_exact_through_eos|not) and
       $wrong_source.units[0].same_id_rival and $wrong_source.first_source_wrong.out==$start;
       "equal_ids_wrong_original_address") |
demand($early_result.first_wrong.index==4 and $early_result.first_wrong.reason=="early_eos" and
       ($early_result.original_source_exact_through_eos|not);"early_eos") |
demand($capped.payload_equal and ($capped.exact_through_eos|not) and $capped.steps==48;"cap_stays_in_eos_denominator")
