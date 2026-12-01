# Read only the previously released TRAIN inputs, gold, and truth.
def keyed:
  reduce .[] as $row ({}; if has($row.case_id) then error("duplicate case ID") else .[$row.case_id] = $row end);
def banned:
  test("genome|sclaveni|jordanes";"i");
def position:
  if .start == null and .end == null then true
  else .start >= 0 and .end > .start and (.end - .start) <= 8 end;
($input | keyed) as $inputs | ($truth | keyed) as $truths | ($gold | keyed) as $labels |
if ($inputs|length)!=294 or ($truths|length)!=294 or ($labels|length)!=294
   or ($inputs|keys)!=($labels|keys) or ($truths|keys)!=($labels|keys)
then error("unexpected authenticated TRAIN inventory") else
[
  $gold[] as $a | $labels[$a.swapped_case_id] as $b
  | select($a.case_id < $b.case_id)
  | $truths[$a.case_id] as $ta | $truths[$b.case_id] as $tb
  | [
      [$a,$ta,$inputs[$a.case_id]],
      [$b,$tb,$inputs[$b.case_id]]
    ] as $rows
  | if $b.swapped_case_id != $a.case_id or $a.group != $b.group
       or $ta.passage_sha256 != $tb.passage_sha256 or $ta.article != $tb.article
       or ($rows|any(.[]; .[1].swapped_case_id != .[0].swapped_case_id)) then error("malformed reciprocal pair")
    else . end
  | select(($a|position) and ($b|position) and [$a.start,$a.end] != [$b.start,$b.end])
  | select($rows|all(.[]; ((.[1].article + " " + .[2].text)|banned|not)))
  | {$rows}
]
| if length == 0 then error("empty reciprocal roster") else . end
end
