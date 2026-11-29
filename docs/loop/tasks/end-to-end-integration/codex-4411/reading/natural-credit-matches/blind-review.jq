group_by(.group.questions | map(.id) | sort)
| map(
    if (map(.group.edited_slot) | sort) != [0, 1]
      or (map(.group.passage) | unique | length) != 1
      or (map(.group.edited_passage) | unique | length) != 2
      or (map(.group.questions | map(.question)) | unique | length) != 1
      or any(.[]; .group.passage == .group.edited_passage)
    then error("ambiguous candidate pair")
    else sort_by(.group.id)
    end
    | .[0].group.id as $opaque
    | (.[0].group.questions | map(.question)) as $questions
    | {
        pair_id: $opaque,
        passage_original: .[0].group.passage,
        passage_a: .[0].group.edited_passage,
        passage_b: .[1].group.edited_passage,
        questions: (
          if ($opaque[0:1] | test("[0-7]")) then $questions else ($questions | reverse) end
          | {question_a: .[0], question_b: .[1]}
        )
      }
  )
| sort_by(.pair_id)
| .[]
