# This reads existing TRAIN labels only after the blind proposal seal.
def require($ok;$reason): if $ok then . else error($reason) end;
def index_rows: . as $rows | INDEX(.case_id) |
  require(length == ($rows|length); "repeated case ID");
def supported($g;$t;$o):
  $o.user as [$lo,$hi] | $o.ids as $ids |
  $t.expected_ids as $answer | $t.response_lexical_offset as $offset |
  $g.start as $start | $g.end as $end |
  require(0 <= $lo and $lo <= $start and $start < $end and $end <= $hi and $hi <= ($ids|length); "address bounds") |
  $ids[$start:$end] as $span |
  require(($span == $t.source_ids) and ($answer[-1] == 1) and
          (($answer[:-1]|index(1)) == null) and ($offset == 0 or $offset == 1) and
          $answer[$offset:($offset+($span|length))] == $span; "inconsistent source/reference") |
  [range($lo;$hi) as $p | select($ids[$p] == $ids[$start]) | $p] as $starts |
  [$starts[] as $p | select($p+($span|length) <= $hi and
       $ids[$p:($p+($span|length))] == $span) | $p] as $replicas |
  {source:true,first_id:$answer[0],copy_id:$ids[$start],
   direct_first_correct:($ids[$start]==$answer[0]), full_body_from_span:($span==$answer[:-1]),
   duplicate_id:(($starts|length)>1),duplicate_span:(($replicas|length)>1),
   only_format_prefix_needed:($offset==1 and $span==$answer[1:-1])};
def count_true($k): map(select(.[$k] == true))|length;
($open|index_rows) as $o | ($truth|index_rows) as $t | ($gold|index_rows) as $g |
require((($g|keys) - ($o|keys) | length)==0 and ($t|keys)==($g|keys); "joined case set") |
[$gold[] as $r | $r.case_id as $id | $t[$id] as $tr |
 require($g[$r.swapped_case_id].swapped_case_id==$id and $g[$r.swapped_case_id].group==$r.group; "broken pair") |
 (if $r.start==null then
    require($r.end==null and $tr.source_ids==null and $tr.expected_ids==null; "NoSource has answer labels") | {source:false}
  else supported($r;$tr;$o[$id]) end) + {group:$r.group}] as $rows |
($rows|map(select(.source))) as $pos |
($rows|group_by(.group) | require(all(.[];length==2);"pair size")) as $pairs |
($pairs|map(select(all(.[];.source)))) as $both |
{rows:($rows|length), pairs:($pairs|length), supported:($pos|length),
 no_source_without_canonical_reply:($rows|map(select(.source==false))|length),
 correct_first_id_given_exact_start:($pos|count_true("direct_first_correct")),
 exact_reference_body_given_gold_span:($pos|count_true("full_body_from_span")),
 reference_body_needs_single_leading_id:($pos|count_true("only_format_prefix_needed")),
 multiple_user_sites_with_same_source_first_id:($pos|count_true("duplicate_id")),
 multiple_user_sites_with_same_whole_span:($pos|count_true("duplicate_span")),
 two_supported_pairs:($both|length),
 different_reference_first_ids:($both|map(select(.[0].first_id!=.[1].first_id))|length),
 both_first_ids_correct_given_exact_starts:($both|map(select(all(.[];.direct_first_correct)))|length),
 both_reference_bodies_exact_given_spans:($both|map(select(all(.[];.full_body_from_span)))|length)}
