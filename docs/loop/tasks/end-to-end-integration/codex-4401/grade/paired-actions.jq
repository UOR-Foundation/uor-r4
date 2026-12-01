def paired:
  sort_by(.capture.pair_id)
  | group_by(.capture.pair_id)
  | map(
      if length != 2 or (map(.mode) | sort) != ["long", "short"] then
        error("missing or duplicate pair member")
      else .
      end
    );

def counts:
  paired
  | map({
      both_openings: all(.[]; .grade.matching_opening),
      both_actions: all(.[]; .grade.next_action_exact == true),
      both_successors: all(.[]; .grade.next_id_exact == true)
    })
  | {
      pairs: length,
      pairs_with_both_openings: (map(select(.both_openings)) | length),
      requested_stop_and_any_valid_continuation_given_both_openings:
        (map(select(.both_openings and .both_actions)) | length),
      requested_stop_and_exact_successor_given_both_openings:
        (map(select(.both_openings and .both_successors)) | length)
    };

map(select(has("mode")))
| sort_by(.tape)
| group_by(.tape)
| map({
    tape: .[0].tape,
    all: counts,
    by_color: (
      sort_by(.color)
      | group_by(.color)
      | map({color: .[0].color, counts: counts})
    ),
    by_assignment: (
      sort_by(.factors[4])
      | group_by(.factors[4])
      | map({assignment: .[0].factors[4], counts: counts})
    )
  })
