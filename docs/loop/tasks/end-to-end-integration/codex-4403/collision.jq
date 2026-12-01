def need($ok;$message): if $ok then . else error($message) end;
def entries: map(.[1:9]);
def collisions($g):
  .[$g] as $gold
  | [to_entries[] | select((.value|tojson) == ($gold|tojson)) | .key]
  | {same_vector:length, earlier_same:map(select(. < $g))};
def geometry($a;$b):
  {same_passage: ($a.tokens == $b.tokens and ($a.tokens|length) > 0),
   same_entry_geometry: (($a.entries|tojson) == ($b.entries|tojson) and ($a.entries|length) > 0),
   same_full_sites: (($a.sites|tojson) == ($b.sites|tojson) and ($a.sites|length) > 0)};
def decode($w):
  $w[52] as $n | $w[53:53+$n] as $offset | $w[53+$n:] as $rows
  | need($n == 64 and $offset[0] == 0; "packet row table")
  | [range($n) as $i
     | $rows[$offset[$i]:($offset[$i+1] // ($rows|length))]
     | .[0] as $m
     | need(length == 3 + 11*$m and .[1:3] == [4294967295,4294967295]; "packet row layout")
     | [range($m) as $j | .[3+11*$j:3+11*($j+1)]]];
def count(condition): map(select(condition)) | length;
def median: sort | if length == 0 then null else (.[(length-1)/2|floor]+.[length/2|floor])/2 end;
def summary:
  . as $pairs | [$pairs[].rows[]] as $rows
  | {pairs:($pairs|length),
     rows:($rows|length),
     observed_ranks:($rows|count(.observed != null)),
     published_source_ranges:($rows|count(.gold != null)),
     rows_published_range_without_vectors:($rows|count(.gold!=null and .collision==null)),
     rows_no_published_range:($rows|count(.gold == null)),
     gold_earlier_identical:($rows|count(.gold != null and (.collision.earlier_same|length)>0)),
     gold_first_of_duplicate_class:($rows|count(.collision.same_vector > 1 and (.collision.earlier_same|length)==0)),
     gold_unique_vector:($rows|count(.collision.same_vector == 1)),
     gold_unique_defeated_in_observed_order:($rows|count(.collision.same_vector == 1 and .observed.rank > 1)),
     gold_unique_nonpositive_in_observed_order:($rows|count(.collision.same_vector == 1 and .observed != null and .observed.margin <= 0)),
     observed_range_score_positive:($rows|count(.observed.margin > 0)),
     observed_gold_entry_selected:($rows|count(.observed.selected)),
     observed_rank_histogram:([$rows[]|.observed.rank|select(.!=null)]|group_by(.)|map({rank:.[0],rows:length})),
     observed_rank_median:([$rows[]|.observed.rank|select(.!=null)]|median),
     observed_signed_margin_range:([$rows[]|.observed.margin|select(.!=null)]|[min,max]),
     pairs_both_ranges:($pairs|count(.both_ranges)),
     pairs_any_earlier_identical:($pairs|count(.early_collision)),
     pairs_same_nonempty_passage:($pairs|count(.same_passage)),
     pairs_same_passage_same_entry_geometry:($pairs|count(.same_passage and .same_entry_geometry)),
     pairs_same_passage_same_full_sites:($pairs|count(.same_passage and .same_full_sites)),
     pairs_distinct_gold_same_entry_geometry:($pairs|count(.input_collision)),
     pairs_distinct_gold_same_full_sites:($pairs|count(.input_collision and .same_full_sites)),
     pairs_excluded_by_either_collision:($pairs|count(.early_collision or .input_collision)),
     pairs_both_ranges_but_missing_vectors:($pairs|count(.both_ranges and (.both_vectors|not))),
     pairs_both_ranges_remaining_upper_bound:($pairs|count(.both_vectors and (.early_collision or .input_collision|not))),
     pairs_observed_both_selected:($pairs|count(all(.rows[];.observed.selected)))
  };
if $test then
  [0,0,0,0,0,0,0,0] as $a | [0,0,0,0,0,0,0,1] as $b
  | need(([$a,$b,$a]|collisions(2)) == {same_vector:2,earlier_same:[0]}; "planted earlier duplicate")
  | need(([$a,$b,$a]|collisions(0)) == {same_vector:2,earlier_same:[]}; "planted later duplicate")
  | need(([$a,$b,$a]|collisions(1)) == {same_vector:1,earlier_same:[]}; "planted distinguishable eighth coordinate")
  | need((([10,0,0,0,0,0,0,0,0,20,0,0,0,0,0,0,0,1] as $w | [$w[1:9],$w[10:18]]) | collisions(1)) == {same_vector:1,earlier_same:[]}; "planted distinct slices from packet")
  | need((geometry({tokens:[1,2],entries:[$a,$b],sites:[1,2]};{tokens:[1,2],entries:[$a,$b],sites:[3,4]}) | [.same_passage,.same_entry_geometry,.same_full_sites]) == [true,true,false]; "planted array contrast")
  | need((geometry({tokens:[1,2],entries:[$a,$b],sites:[1,2]};{tokens:[1,2],entries:[$a,$a],sites:[3,4]}) | [.same_passage,.same_entry_geometry,.same_full_sites]) == [true,false,false]; "planted distinguishable question arrays")
  | {planted_controls:"6/6"}
else
  (decode($packet[0])) as $sites
  | ($truth | INDEX(.id|tostring)) as $truth_by_id
  | need(($sites|length) == ($aligned|length) and ($aligned|length) == ($replay|length); "row count")
  | [range($aligned|length) as $i
     | $aligned[$i] as $a | $replay[$i] as $r | $truth_by_id[$a.id|tostring] as $t
     | $sites[$i] as $s | ($s|entries) as $entries
     | need($t!=null and $r.id==$a.id and (($s|map(.[0]))==$a.source or (($s|length)==0 and (($a.source|length)>512 or ($a.question|length)>64 or ($a.source|length)==0 or ($a.question|length)==0))); ([$a.id,$r.id,($s|length),($a.source|length),($a.question|length)]|tostring))
     | select($t.domain=="squad")
     | $t.aligned.source_tokens as $range
     | $range.start as $g
     | need(($range==null or ($g>=0 and $range.end>$g and $range.end<=($a.source|length))) and ($a.answer==null or $a.answer==$range); "published gold range mismatch")
     | ($r.gold_entry) as $obs
     | need(($a.answer==null) == ($obs==null); "observed rank admission mismatch")
     | (if $g==null or ($s|length)==0 then null else $entries|collisions($g) end) as $c
     | need($obs==null or ($obs.identical_sites==$c.same_vector and $obs.earlier_tied_sites>=($c.earlier_same|length)); ([$a.id,$g,$obs,$c,$entries[0:8]]|tostring))
     | {id:$a.id,pair:$t.pair,partner:$t.partner_id,tokens:$a.source,entries:$entries,sites:$s,gold:$g,collision:$c,
        observed:(if $obs==null then null else {rank:(1+$obs.better_sites+$obs.earlier_tied_sites),margin:$obs.gold_margin,best_margin:$obs.best_margin,selected:($r.start==$g)} end)}
     | need(.observed==null or .observed.selected==(.observed.rank==1 and .observed.margin>0); "observed selection mismatch")]
  | group_by(.pair)
  | map(need(length==2 and .[0].id==.[1].partner and .[1].id==.[0].partner; "pair identity")
        | . as $r | geometry(.[0];.[1])
        | .both_ranges=($r[0].gold!=null and $r[1].gold!=null)
        | .both_vectors=all($r[];.collision!=null)
        | .early_collision=any($r[]; (.collision.earlier_same|length)>0)
        | .input_collision=(.both_ranges and .same_passage and .same_entry_geometry and $r[0].gold!=$r[1].gold)
        | .pair=$r[0].pair
        | .rows=[$r[]|del(.tokens,.entries,.sites,.pair,.partner)])
  | need(length==16; "split pair count")
  | {aggregate:summary, pairs:.}
end
