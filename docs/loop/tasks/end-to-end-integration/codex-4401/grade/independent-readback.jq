def indexed(key):
  reduce .[] as $row ({}; ($row | key | tostring) as $id
    | if has($id) then error("duplicate row " + $id) else .[$id] = $row end);

def validate($actual; $expected):
  if ($actual | keys) != ($expected | keys) then error("ordinary and truth IDs differ") else . end;

def mismatch($target; $actual):
  first(range(0; ([($target|length), ($actual|length)] | max))
    | select($target[.] != $actual[.])
    | {index: ., expected: $target[.], actual: $actual[.]}) // null;

if $kind == "human" then
  (indexed(.id)) as $ordinary
  | ($truth | indexed(.id)) as $target
  | validate($ordinary; $target)
  | [$truth[] | select(.domain == "squad_train") | . as $gold
      | $ordinary[($gold.id|tostring)] as $row
      | {
          id: $gold.id,
          exact: ($row.stop == "eos" and $row.emitted == $gold.expected),
          first_wrong: mismatch($gold.expected; $row.emitted)
        }] as $human
  | if ($human|length) != 32 then error("wrong human guard size") else
      {rows: ($human|length), exact: ($human|map(select(.exact))|length),
       first_wrong_histogram: ($human|group_by(.first_wrong.index)
         | map({index: .[0].first_wrong.index, count: length})),
       per_row: $human}
    end
else
  (indexed(.id)) as $ordinary
  | ($truth | indexed(.case_id)) as $target
  | validate($ordinary; $target)
  | [$truth[] | . as $gold
      | $ordinary[($gold.case_id|tostring)] as $row
      | if $row.pair_id != $gold.pair_id then error("pair identity differs") else
          {
            id: $gold.case_id, pair: $gold.pair_id, mode: $gold.mode,
            color: $gold.opening_ids[0],
            exact: ($row.stop == "eos" and $row.emitted == $gold.answer_ids),
            opening_matches: ($row.emitted[0] == $gold.opening_ids[0]),
            second_matches: ($row.emitted[1] == $gold.answer_ids[1])
          }
        end] as $rows
  | ($rows|group_by(.pair)) as $pairs
  | if ($pairs|length) != 32 or any($pairs[]; (map(.mode)|sort) != ["long", "short"]) then
      error("finality pair conservation failed")
    else
      {rows: ($rows|length), pairs: ($pairs|length), exact_rows: ($rows|map(select(.exact))|length),
       exact_pairs: ($pairs|map(select(all(.[]; .exact)))|length),
       by_color: ($rows|group_by(.color)|map({
         color_id: .[0].color,
         rows: length,
         opening_matches: (map(select(.opening_matches))|length),
         exact_second_id_given_opening: (map(select(.opening_matches and .second_matches))|length)
       }))}
    end
end
