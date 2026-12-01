# Compare frozen arm outcomes on exactly the same histories; first_error is a zero-based offset.
def count_if(p): map(select(p)) | length;
def movement($x;$y): if $x==$y then "same" elif $x==null then "earlier" elif $y==null or $y>$x then "later" else "earlier" end;
def median: sort | length as $n | if $n%2==1 then .[($n/2|floor)] else (.[($n/2)-1]+.[$n/2])/2 end;
def key: [.domain,.cohort,.site]|join("/");
def arm($g;$r): {probe:$g.probe_summaries,ordinary:$g.ordinary_summaries,reads:$r};
$a[0] as $a0 | $b[0] as $b1 | ($b1.probes|INDEX(.probe.id|tostring)) as $other |
[$a0.probes[]| . as $l | $other[(.probe.id|tostring)] as $r |
 if $l.probe!=$r.probe then error("paired contexts or targets differ") else . end |
 .probe as $p | ($p.history_id|tostring) as $id |
 $a0.ordinary_original_then_exchanged[$id][0] as $orig |
 $b1.ordinary_original_then_exchanged[$id][0] as $band |
 {group:($p|key),site:$p.site,id:$p.history_id,pair:$p.pair,own:$p.own,rival:$p.rival,offset:$p.offset,
 base_winner:$l.observation.winner,band_winner:$r.observation.winner,
 base_rank:$l.observation.own.rank,band_rank:$r.observation.own.rank,
 base_pref:$l.observation.preference,band_pref:$r.observation.preference,
 base_margin:$l.observation.own_rival_margin,band_margin:$r.observation.own_rival_margin,
 base_cell_shared:($l.observation.own.cell==$l.observation.rival.cell),band_cell_shared:($r.observation.own.cell==$r.observation.rival.cell),
 base_error:$orig.first_error,band_error:$band.first_error,move:movement($orig.first_error;$band.first_error)}] as $rows |
{band0:arm($a0;$r0[0]),band1:arm($b1;$r1[0]),
 differences:($rows | group_by(.group)|map(. as $g|
  ($g|group_by(.pair)|map({base_both:all(.[];.base_pref=="own"),band_both:all(.[];.band_pref=="own"),
     distinct:(.[0].own!=.[0].rival),base_delta:(map(.base_margin)|add),band_delta:(map(.band_margin)|add),
     same_ranking_level:(all(.[];.base_cell_shared==.band_cell_shared))})) as $pairs |
 {key:$g[0].group,value:{
  distinct_target_pairs:($pairs|count_if(.distinct)),
  same_ranking_level_pairs:($pairs|count_if(.same_ranking_level)),
  difference_of_target_margins:{
    band0:{positive:($pairs|count_if(.distinct and .base_delta>0)),negative:($pairs|count_if(.distinct and .base_delta<0)),zero:($pairs|count_if(.distinct and .base_delta==0))},
    band1:{positive:($pairs|count_if(.distinct and .band_delta>0)),negative:($pairs|count_if(.distinct and .band_delta<0)),zero:($pairs|count_if(.distinct and .band_delta==0))}},
  strict_pairs_gained:($pairs|count_if(.band_both and (.base_both|not))),strict_pairs_lost:($pairs|count_if(.base_both and (.band_both|not))),
  winner_changed:($g|count_if(.base_winner!=.band_winner)),own_rank_improved:($g|count_if(.band_rank<.base_rank)),own_rank_worsened:($g|count_if(.band_rank>.base_rank)),
  rank_shift_median:($g|map(.band_rank-.base_rank)|median),first_error_later:($g|count_if(.move=="later")),first_error_same:($g|count_if(.move=="same")),first_error_earlier:($g|count_if(.move=="earlier"))}})|from_entries),
 first_error_moved:[$rows[]|select(.site=="opening" and .move!="same")|{id,pair,group,move,base_first_error_1:(if .base_error==null then null else .base_error+1 end),band_first_error_1:(if .band_error==null then null else .band_error+1 end)}]}
