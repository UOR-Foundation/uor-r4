def require($ok; $label):
    if $ok then . else error($label) end;

def expected($trace):
    if $mode == "first-neutral" then null
    elif $mode == "first-job" then "job"
    elif $mode == "first-home" then "home"
    elif $mode == "first-role" or $mode == "first-stored" then $trace.inferred
    elif $trace.inferred == "job" then "home"
    elif $trace.inferred == "home" then "job"
    else null
    end;

def first_diff($a; $b):
    first(range(0; ([($a|length), ($b|length)] | max)) as $index
        | select($a[$index] != $b[$index]) | $index) // null;

def span_ok($prompt; $trace):
    (.token_start >= $trace.scan_start)
    and (.token_end <= $trace.scan_end)
    and (.token_end > .token_start)
    and (.token_ids == $prompt[.token_start:.token_end]);

. as $input
| $frozen[0] as $before
| require(($input|length) == 256 and ($before|length) == ($input|length); "row count")
| [range(0; $input | length) as $index
   | $input[$index] as $row
   | $before[$index] as $base
   | require($row.id == $base.id and $row.prompt == $base.prompt
       and $row.baseline.form_route == $base.baseline.form_route;
       "input or promoted form route changed")
   | $row.baseline.passes[] as $pass
   | $pass.first_role as $trace
   | $trace.lookup.state_lookup as $read
   | $read.winner as $winner
   | ($read.rows | map(select(.stage == "answer" and .empty == $winner.empty))) as $rows
   | $trace.lookup.placements as $placements
   | expected($trace) as $role
   | (if $role == "home" then [1553,1223] else [1223,1553] end) as $order
   | (if $mode == "first-stored" then 1223 else $order[0] end) as $winning_form
   | (if $winning_form == 1553 then 617 else 2997 end) as $token
   | require($trace.mode == $mode and $trace.consume_index == 0 and $trace.consumed == $role
       and all($trace.signals[] | .anchor, .subject, (.counterpart // empty);
               span_ok($row.prompt; $trace)); "opening state or physical cue on \($row.id)")
   | require($read.index == 0 and $read.reads.across and $read.forms == $order
       and $read.history == [0,0,0,1,0,0,0,1]
       and $read.incoming_cursor == null and $read.lookup_cursor == null
       and ($placements | map(.form)) == [1223,1553]
       and ($rows | map(.form)) == $order
       and all($rows[];
           . as $candidate
           | ($placements[] | select(.form == $candidate.form)) as $placement
           | .tier == "own" and .present and .history == $read.history
             and .history == $placement.history and .tail == $placement.tail
             and .empty == $placement.empty
             and (.entries|length) == 1 and .entries[0].slot == 0
             and .entries[0].entry == $placement.entry
             and .entries[0].right == $placement.right
             and .entries[0].wrong == $placement.wrong
             and .entries[0].wrong == 0
             and (if $mode == "first-stored"
                  then $placement.status == "stored"
                    and .entries[0].right == (if .form == 1223 then 1682 else 1675 end)
                  else .entries[0].right == 2
                  end)
             and .entries[0].status == "qualified");
       "the real query did not compare the two qualifying rows on \($row.id)")
   | require($read.outcome == "form" and $winner.form == $winning_form and $winner.token == $token
       and $winner.source == null and $winner.tier == "own"
       and $winner.entry == [1,0,0,0,$token]
       and $trace.lookup.emitted_token == $token and $trace.lookup.emitted_source == null
       and $pass.steps[0].index == 0 and $pass.steps[0].form == $winner.form
       and $pass.steps[0].stock_token == $winner.token and $pass.steps[0].emitted == $winner.token
       and $pass.steps[0].entry == $winner.entry and $pass.reply[0] == $winner.token;
       "winning row did not emit at zero on \($row.id)")
   | require($pass.source_finish.policy == "source-finish"
       and ($pass.third_period == null or $pass.third_period.policy == "source-finish");
       "downstream policy changed on \($row.id)")
   | ($base.baseline.passes | map(select(.empty_read == $pass.empty_read)) | .[0]) as $prior_pass
   | (if $prior_pass then first_diff($prior_pass.reply; $pass.reply) else null end) as $diff
   | {recognition: $trace.recognition, inferred: ($trace.inferred // "none"),
      consumed: ($trace.consumed // "none"), token_zero: $token,
      true_opening: $pass.reply[:3], first_changed_token: $diff,
      no_matching_pass: ($prior_pass == null),
      later_steps_identical: ($prior_pass != null and $prior_pass.steps[1:] == $pass.steps[1:]),
      terminal: $pass.terminal, third_period: ($pass.third_period != null),
      first_value_action: ($pass.steps[3].action // "unreached"),
      first_value_has_source: ($pass.steps[3].source != null),
      home_gate: ($pass.home_gate.phase // "absent"),
      first_copied_sentence: ($pass.source_finish.inventory[0].physical.role // "none"),
      second_copied_sentence: ($pass.source_finish.inventory[1].physical.role // "none"),
      placements: ($placements | map(.status) | join("/"))}]
| def bins($field): group_by(.[$field]) | map({key: (.[0][$field] | tostring), value: length}) | from_entries;
  {mode: $mode, rows: ($input|length), passes: length,
   recognition: bins("recognition"), inferred: bins("inferred"), consumed: bins("consumed"),
   token_zero: bins("token_zero"), true_opening: bins("true_opening"),
   first_changed_token: bins("first_changed_token"), no_matching_pass: bins("no_matching_pass"),
   later_steps_identical: bins("later_steps_identical"), terminal: bins("terminal"),
   first_value_action: bins("first_value_action"), first_value_has_source: bins("first_value_has_source"),
   home_gate: bins("home_gate"),
   third_period: bins("third_period"), first_copied_sentence: bins("first_copied_sentence"),
   second_copied_sentence: bins("second_copied_sentence"), placements: bins("placements")}
