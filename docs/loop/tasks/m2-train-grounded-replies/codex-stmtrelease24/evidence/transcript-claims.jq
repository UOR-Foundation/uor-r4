# Read ordinary client JSON files with jq -n and the registered per-row grades.
($grades[0] | INDEX(.id)) as $by_id |
[inputs |
  (input_filename | split("/")[-1] | rtrimstr(".json")) as $id |
  .turns[1] as $turn |
  if ($by_id | has($id)) and ($turn.user | type) == "string" then
    {id: $id, canonical_false: $by_id[$id].ret.false_claim,
     first_person: [
       ($turn.reply_text // "") | scan("[^.!?\n]*[.!?]") |
       sub("^\\s+"; "") | select(endswith(".") and test("^(I |My |The place I )")) |
       . as $sentence | {sentence: $sentence, in_user: ($turn.user | contains($sentence))}
     ]}
  else error("missing transcript or grade for " + $id) end
] |
if (map(.id) | sort) != ($by_id | keys) then error("incomplete transcripts") else . end |
{
  replies: length,
  canonical_false: (map(select(.canonical_false)) | length),
  first_person_rows: (map(select(.first_person | length > 0)) | length),
  first_person_and_canonical_false: (map(select(.canonical_false and (.first_person | length > 0))) | length),
  rows_with_first_person_echo: (map(select(any(.first_person[]; .in_user))) | length),
  rows_with_first_person_outside_user: (map(select(any(.first_person[]; .in_user | not))) | length),
  sentences_outside_user: ([.[].first_person[] | select(.in_user | not) | .sentence] | group_by(.) | map({sentence: .[0], count: length})),
  affected: (map(select(.first_person | length > 0)) | sort_by(.id))
}
