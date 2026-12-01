def answers($group; $view; $edited):
  $view.questions
  | with_entries(
      .value as $question
      | [$group.questions[] | select(.question == $question)] as $match
      | if ($match | length) != 1 then error("ambiguous blind question") else
          .value = (if $edited then $match[0].edited_answer else $match[0].answer end)
        end
    );
group_by(.group.questions | map(.id) | sort)
| map(
    sort_by(.group.id) | map(.group) as $group
    | [$blind[] | select(.pair_id == $group[0].id)] as $views
    | if ($views | length) != 1 then error("ambiguous blind pair") else $views[0] end as $view
    | if $view.passage_original != $group[0].passage
      or $view.passage_a != $group[0].edited_passage
      or $view.passage_b != $group[1].edited_passage
    then error("blind passage ordering mismatch")
    else {
        pair_id: $view.pair_id,
        answers: {
          passage_original: answers($group[0]; $view; false),
          passage_a: answers($group[0]; $view; true),
          passage_b: answers($group[1]; $view; true)
        }
      }
    end
  )
| sort_by(.pair_id)
| .[]
