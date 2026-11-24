($wrong[0].rows | INDEX(.id)) as $rival
| ($ref[0].rows | INDEX(.id)) as $reference
| [.rows[] | select($reference[.id].pending == "job")
   | . as $auth | $rival[.id] as $other
   | {same_first_tokens: ($auth.passes[0].reply == $other.passes[0].reply),
      distinct_openers: ($auth.passes[0].job_opener_receipt.source != $other.passes[0].job_opener_receipt.source),
      both_retried: ([$auth, $other] | all(.passes | length == 2)),
      same_fallback_and_steps: ($auth.passes[-1] == $other.passes[-1])}]
| {repeat_rows: length, same_first_tokens: map(select(.same_first_tokens)) | length,
   distinct_openers: map(select(.distinct_openers)) | length,
   both_retried: map(select(.both_retried)) | length,
   same_fallback_and_steps: map(select(.same_fallback_and_steps)) | length}
| select(all(.[]; . == 32))
