($raw[0].rows | INDEX(.id)) as $observed
| ($archived[0].rows | INDEX(.id)) as $old
| ($rivals[0].rows | INDEX(.id)) as $rival
| [$ref[0].rows[] | . as $ref
  | $observed[.id] as $actual
  | $old[.id] as $previous
  | $rival[.id] as $address
  | $actual.passes[0] as $first
  | ($first.steps | map(.emitted)) as $words
  | $first.job_opener_receipt as $opener
  | ($ref.home_period + 1) as $boundary
  | {
      id, pending, terminal:$first.terminal, rival_after_job:$address.rival_next_token_id,
      preserved_history:(.reached and .first_prompt == $previous.first_prompt and
          .first_reply == $previous.first_reply and .first_stop == "eos" and
          .sources == $previous.sources and
          .prompt[:(.sources.home.period+1)] == $previous.prompt[:(.sources.home.period+1)]),
      original_copies:($words[:$boundary] == .expected[:$boundary] and
          all(range(0;$boundary); . as $i |
              $ref.copy[$i] == null or $first.steps[$i].source == $ref.copy[$i]) and
          [$first.steps[]|select(.release_armed)|.source][:2] == [.sources.job.period,.sources.home.period] and
          any($first.release_receipts[]; .pending == "home" and .status == "selected")),
      rival_available:($address != null and .prompt[$address.rival_your_index:($address.rival_your_index+2)] == [2997,1541] and
          $address.rival_next_token_id != 435),
      reached_fixed_boundary:(if .pending == "stop" then
          ($actual.passes | length) == 1 and $words == .expected and
          $first.post_home_receipt.pending == "stop" and $first.post_home_receipt.status == "selected" and
          $first.post_home_receipt.donor_pair_key == 393486451 and
          $first.post_home_receipt.ladder_read.token == 1 and $opener == null
        else
          $first.post_home_receipt.pending == "job" and $first.post_home_receipt.index == $boundary and
          $opener.status == "selected" and $opener.index == $boundary and
          $opener.operator == "Entry::Next" and $opener.original_assistant_opener_form == 1223 and
          $opener.source == $address.assistant_your_index and $opener.authenticated_source == $opener.source and
          $opener.source_successor_index == $address.assistant_job_index and $opener.source_successor_token == 1541 and
          $first.steps[$boundary].emitted == 2997 and $first.steps[$boundary].source == $opener.source and
          $first.exhaustion.index == ($boundary+1) and $first.exhaustion.incoming_cursor == $opener.source and
          ($actual.passes|length) == 2
        end)
    } | .valid = (.preserved_history and .original_copies and .rival_available and .reached_fixed_boundary)]
