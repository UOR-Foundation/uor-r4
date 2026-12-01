# Bind host-verified conditional rows to exact passage text and supplied response IDs.
if .physically_cross_checked != true or .observations != 72 then error("candidate parity missing") else . end
| [.results[] as $r
   | $truth[$r.row] as $ref
   | ($blind[] | select(.id == $ref.id)) as $b
   | if $r.expected != $ref.target_ids[4] then error("row/target mismatch") else . end
   | ($b.messages[0].content | capture("^(?<passage>.+[.!?]) (?<question>[^.!?]+[?])$")) as $text
   | {arm:$r.arm, row:$r.row, input:[$text.passage,$ref.target_ids[:4]], question:$text.question,
      expected:$r.expected, winner:$r.greedy_id}]
| group_by(.arm)
| map(. as $rows
    | if ($rows|map(.row)|sort) != [range(0;12)] then error("incomplete arm") else . end
    | (group_by(.input) | map(select(length > 1))) as $shared
    | if ($shared|length) != 3 or
         any($shared[]; length != 2 or (map(.question)|unique|length) != 2 or
              (map(.expected)|unique|length) != 2) then error("wrong question contrasts") else . end
    | {arm:$rows[0].arm, same_passage_and_prefix_pairs:($shared|length),
       identical_winners:([$shared[]|select((map(.winner)|unique|length)==1)]|length),
       both_requested_digits_win:([$shared[]|select(all(.[];.winner==.expected))]|length),
       all_outputs_compatible_with_ignoring_question:all($shared[];(map(.winner)|unique|length)==1)})
| if length == 6 then . else error("incomplete six-arm observation") end
