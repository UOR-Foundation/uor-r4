# Input is the complete graded ordinary JSONL, slurped with jq -s.
def tally: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def mistakes:
  map(select(.first_wrong_index != null) |
    {offset:.first_wrong_index, expected:.first_wrong_expected, actual:.first_wrong_actual}) |
  group_by([.offset,.expected,.actual]) | map(.[0]+{rows:length}) |
  sort_by([-.rows,.offset,.expected,.actual]);
def arm:
  . as $rows |
  {
    replies: length,
    exact_through_eos: (map(select(.exact_through_eos))|length),
    pairs: (group_by(.pair)|length),
    both_exact: (group_by(.pair)|map(select(length == 2 and all(.[]; .exact_through_eos)))|length),
    first_error_offsets: (map(if .exact_through_eos then "exact" elif .censored then "censored" else .first_wrong_index end)|tally),
    stop_reasons: (map(.stop_reason)|tally),
    most_common_first_errors: (mistakes|.[:4])
  };
def endpoint:
  . as $all |
  (map(select(.condition=="baseline")) | INDEX(.id|tostring)) as $baseline |
  (map(select(.condition=="true"))) as $supplied |
  {
    arms: (map(select(.condition|startswith("cap_")|not))|group_by(.condition)|map({key:.[0].condition,value:arm})|from_entries),
    caps: (map(select(.condition|startswith("cap_")))|{count:length, passed:map(select(.cap_control_passed==true))|length}),
    supplied_vs_stock: ($supplied|map(. as $s | $baseline[.id|tostring] as $b |
      if .exact_through_eos then "became_exact" elif .first_wrong_index > $b.first_wrong_index then "later"
      elif .first_wrong_index < $b.first_wrong_index then "earlier" else "same" end)|tally),
    last_source_byte_period: ($supplied|map(select(.source_copy_count>0))|group_by(.source_ends_in_period)|
      map({period:.[0].source_ends_in_period,rows:length,eos:map(select(.release_id==1))|length})),
    most_frequent_terminal_ids: ($supplied|map(select(.source_copy_count>0))|group_by(.source_last_id)|
      map({id:.[0].source_last_id,rows:length,eos:map(select(.release_id==1))|length})|sort_by([-.rows,.id])|.[:8]),
    supplied_examples: ([$supplied[] | select(.id==1 or .id==6 or .id==137 or .id==154 or
      (.first_wrong_index!=null and .source_copy_count>0)) |
      {id,pair,side,source_range:.actual_source_range,copied:.source_copy_count,stock_first_wrong:$baseline[.id|tostring].first_wrong_index,
      first_wrong:.first_wrong_index, expected:.first_wrong_expected, actual:.first_wrong_actual, release:.release_id, exact:.exact_through_eos}]
      | group_by(if (.first_wrong!=null and .copied>0) then "bad_release" else "example" end) | map(.[:4])|add)
  };
if length != 1788 or any(.[]; (.errors|length)>0) then error("incomplete or invalid ordinary grade") else
 . as $rows |
 (group_by(.endpoint)|map({key:.[0].endpoint,value:endpoint})|from_entries) +
 {same_supplied_rows:(
   $rows | map(select(.condition=="true")) | group_by(.id) |
   map(if length!=2 or ([.[].endpoint]|sort)!=["paired","zero"] then error("bad endpoint join") else
     (INDEX(.endpoint)) as $e |
     if $e.zero.exact_through_eos and $e.paired.exact_through_eos then "both_exact"
     elif $e.zero.exact_through_eos then "zero_only" elif $e.paired.exact_through_eos then "paired_only"
     else "neither" end end) | tally
 )} end
