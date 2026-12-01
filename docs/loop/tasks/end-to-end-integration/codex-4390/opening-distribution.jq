# Inputs are an ordinary capture on stdin and --slurpfile tape TRAIN.jsonl.
# The caller verifies complete ordinary / physical row equality before this join.
.rows as $rows
| ($rows | INDEX(.id | tostring)) as $by_id
| if ($rows | length) != 178 or ($by_id | length) != 178 or ($tape | length) != 178
  then error("invalid released cohort") else . end
| [$tape | group_by(.pair)[] | sort_by(.side) as $pair
   | if ($pair | map(.side)) != ["A","B"] then error("invalid pair") else . end
   | [$pair[] | . as $g | $by_id[($g.id | tostring)] as $r
      | if $r.id != $g.id or ($r.emitted | length) == 0 or $g.prefix[0] != 0
        then error("mismatched row") else . end
      | {stream:$r.emitted, stop:$r.stop, expected:$g.expected[0]}]]
  as $pairs
| if ($pairs|length) != 89 then error("invalid number of pairs") else . end
| def histogram: group_by(.) | map({id:.[0], rows:length}) | sort_by(-.rows, .id);
  {
    pairs: ($pairs | length),
    different_opening: ([$pairs[] | select(.[0].stream[0] != .[1].stream[0])] | length),
    different_reply: ([$pairs[] | select(.[0].stream != .[1].stream or .[0].stop != .[1].stop)] | length),
    same_question_both_own_opening: ([$pairs[] | select(all(.[]; .stream[0] == .expected))] | length),
    emitted_openings: ([$pairs[][] | .stream[0]] | histogram),
    reference_openings: ([$pairs[][] | .expected] | histogram)
  }
