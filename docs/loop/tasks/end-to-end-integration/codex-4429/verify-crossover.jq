# slurp crossed rows with --slurpfile fit evidence/observations.jsonl
def need($ok; $why): if $ok then . else error($why) end;
def names: [["Adela","Alaric"],["Nathan","Truman"],["Brett","Erica"]];
def objects: [["arrow","balloon"],["rod","penny"],["kayak","nail"]];
def stats: {n:length, positive:(map(select(.signed>0))|length),negative:(map(select(.signed<0))|length),
  reciprocal_positive:(group_by([.actors,.values,.swapped_facts,.reversed])|map(select(all(.[];.signed>0)))|length),
  reciprocal_negative:(group_by([.actors,.values,.swapped_facts,.reversed])|map(select(all(.[];.signed<0)))|length),
  complete_positive_cells:(group_by([.actors,.values])|map(select(all(.[];.signed>0)))|length),
  complete_negative_cells:(group_by([.actors,.values])|map(select(all(.[];.signed<0)))|length)};
. as $all
| need(length==217 and .[-1]=={event:"complete",diagonal_checks:72,replies:216};"coverage receipt differs")
| .[:-1] as $rows
| need(($rows|map([.arm,.actors,.values,.swapped_facts,.reversed,.side]))==
  [("frozen","correct","exchanged") as $m|names[] as $a|objects[] as $v|
   (false,true) as $s|(false,true) as $r|(0,1) as $q|[$m,$a,$v,$s,$r,$q]];
  "crossover roster or arm order differs")
| need(all($rows[];. as $r|.event=="reply" and (.prefix_sha|test("^[0-9a-f]{64}$")) and .gold_step!=.partner_step and
    .gold_id!=.partner_id and .contains_gold_id==((.ids|index($r.gold_id))!=null) and
    .contains_partner_id==((.ids|index($r.partner_id))!=null) and (.ids|length)<=32 and
    (.gold_mass>=0 and .gold_mass<=32768) and .gold_rank>=1); "invalid reply record")
| need(($rows|group_by([.actors,.values,.swapped_facts,.reversed,.side])|all(.[]; (map(.prefix_sha)|unique|length)==1));
    "input hash differs by model")
| [$rows[] as $r|(names|index([$r.actors])) as $i |select(objects[$i]==$r.values)|
    (if $i==0 then "fit-end" else "transfer" end) as $stage |
    [$fit[]|select(.event=="pair" and .arm==$r.arm and .stage==$stage and .article==$r.actors and
     .swapped_facts==$r.swapped_facts and .reversed==$r.reversed)|.rows[$r.side]] as $old |
    (($old|length)==1 and $r.signed==$old[0].gold_score-$old[0].partner_score and
     $r.gold_rank==$old[0].memory_rank and $r.gold_mass==$old[0].sparse_mass)] as $diag
| need(($diag|length)==72 and all($diag[];.); "diagonal differs from historical fit")
| {verified_diagonal:($diag|length),replies:($rows|length), arms:($rows|group_by(.arm)|map({
    arm:.[0].arm, trained_actors:(map(select(.actors==names[0]))|stats),
    other_actors:(map(select(.actors!=names[0]))|stats), positive_opening_mass:(map(select(.gold_mass>0))|length),
    full_rank_one:(map(select(.gold_rank==1))|length), contains_requested_id:(map(select(.contains_gold_id))|length),
    contains_partner_id:(map(select(.contains_partner_id))|length), natural_eos:(map(select(.stop=="eos"))|length)}))}
