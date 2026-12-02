def require($ok; $label): if $ok then . else error($label) end;

def check_span($prompt; $steps; $entry; $reads; $period):
    if $period == null then true
    else $entry.status == "authenticated"
        and $entry.expected_source == $entry.candidate_source
        and $entry.span.start == $entry.expected_source
        and $entry.span.period == $period.source
        and $reads[-1] == $period and $period.token == 16
        and all(range(0; $reads|length);
            . as $offset | $reads[$offset] as $read | $steps[$read.index] as $step
            | $read.index == $entry.index + $offset
            and $read.source == $entry.expected_source + $offset
            and $read.cursor == $read.source - 1
            and $read.token == $prompt[$read.source]
            and $step.emitted == $read.token and $step.source == $read.source
            and $step.entry == [3,0,0,0,0] and $step.kind == 9
            and (if $offset == 0 then true else
                $read.incoming_cursor == $read.cursor and $read.lookup_cursor == $read.cursor
                and $step.incoming_cursor == $read.cursor and $step.lookup_cursor == $read.cursor
            end)
            and (($read.token == 16) == ($offset + 1 == ($reads|length))))
    end;

def tally($field):
    group_by(.[$field]) | map({key: (.[0][$field] | tostring), value: length}) | from_entries;

. as $output
| $inputs[0].rows as $rows
| require(($output|length) == 256 and ($rows|length) == ($output|length); "wrong historical input length")
| [range(0; $output|length) as $i
   | $output[$i] as $row | $rows[$i] as $input
   | ($frozen_stored[0][$i].baseline.passes) as $stored
   | ($frozen_home[0][$i].baseline.passes) as $home
   | require($row.id == $input.id and $row.prompt == $input.prompt; "physical replay input changed")
   | $row.baseline.passes[] as $pass
   | $pass.role_handoff as $handoff | $pass.first_role as $first
   | ($stored | map(select(.empty_read == $pass.empty_read)) | .[0]) as $old
   | require($handoff.mode == $mode and $handoff.terminal == $pass.terminal
       and $first.inferred == "job" and $first.consume_index == 0
       and $first.signals == $stored[0].first_role.signals
       and $first.lookup.placements == $stored[0].first_role.lookup.placements;
       "frozen recognizer, rows or trace changed on \($row.id)")
   | if $mode == "handoff-wrong" or $mode == "handoff-home" then
         require($first.lookup.state_lookup.forms == [1553]
             and $first.lookup.state_lookup.winner.form == 1553
             and $first.lookup.state_lookup.winner.token == 617
             and $pass.reply[:3] == [617,2097,315]; "original home row did not emit on \($row.id)")
     else require($first.lookup.state_lookup.forms == (if $mode == "home-handoff" then [1223,1553] else [1223] end)
             and $first.lookup.state_lookup.winner.form == 1223
             and $first.lookup.state_lookup.winner.token == 2997
             and ($pass | del(.first_role,.role_handoff)) == ($old | del(.first_role)); "historical job path changed on \($row.id)")
     end
   | if $mode == "handoff-wrong" then
         require($handoff.status == "wrong_address"
             and $handoff.home_entry.expected_source == $input.home_entry_start
             and $handoff.home_entry.candidate_source == $input.job_entry_start
             and $handoff.home_entry.same_token
             and $handoff.home_entry.expected_token == $row.prompt[$input.home_entry_start]
             and $handoff.home_entry.candidate_token == $row.prompt[$input.job_entry_start]
             and $handoff.home_entry.span == null and $handoff.home_reads == []
             and $handoff.home_period == null and $handoff.release == null
             and $handoff.job_entry == null and $handoff.job_reads == []
             and ($pass.steps[1:] == ($home | map(select(.empty_read == $pass.empty_read)) | .[0].steps[1:]));
             "same-token rival affected emission or armed a release on \($row.id)")
     elif $mode == "handoff-home" then
         $handoff.release as $release
         | require($handoff.home_entry.expected_source == $input.home_entry_start
             and $handoff.home_period != null
             and check_span($row.prompt;$pass.steps;$handoff.home_entry;$handoff.home_reads;$handoff.home_period)
             and check_span($row.prompt;$pass.steps;$handoff.job_entry;$handoff.job_reads;$handoff.job_period)
             and $release.index == $handoff.home_period.index + 1
             and $release.period == $handoff.home_period
             and $release.lookup.forms == [1223]
             and $release.lookup.incoming_cursor == $handoff.home_period.source
             and $release.lookup.lookup_cursor == $handoff.home_period.source
             and $release.emitted_token == $pass.steps[$release.index].emitted
             and $release.emitted_source == $pass.steps[$release.index].source
             and (if $release.job_selected then $release.lookup.winner.form == 1223
                     and $release.lookup.winner.token == 2997 and $release.emitted_token == 2997
                  else $handoff.job_entry == null and $handoff.job_reads == [] end);
             "native release or cursor receipts changed on \($row.id)")
     else require($handoff.home_entry == null and $handoff.release == null;
             "historical job path unexpectedly triggered handoff on \($row.id)")
     end
   | if $mode == "handoff-key" or $mode == "handoff-bad-key" then
         (if $mode == "handoff-key" then 1223 else 1553 end) as $form
         | ($first.lookup.placements[] | select(.form == $form)) as $stored_row
         | $handoff.key_recovery as $key
         | require($key.status == "captured" and $key.index == null
             and $key.identity == ($stored_row | {form, history, tail, empty})
             and $key.origin.index == 0 and $key.origin.winner.form == $form
             and $key.origin.winner.entry == $stored_row.entry
             and any($key.origin.rows[] | .entries[];
                 .entry == $stored_row.entry and .right == $stored_row.right and .wrong == $stored_row.wrong)
             and $key.reread == null and $key.consumed_token == null;
             "original key capture changed or consumed on job path on \($row.id)")
     else require($handoff.key_recovery == null; "extra key capture outside keyed arms on \($row.id)")
     end
   | {status: $handoff.status, terminal: $pass.terminal, home_period: ($handoff.home_period != null),
      release: ($handoff.release != null), release_outcome: ($handoff.release.lookup.outcome // "unreached"),
      release_token: $handoff.release.emitted_token,
      job_selected: ($handoff.release.job_selected // false), job_period: ($handoff.job_period != null),
      third_period: ($pass.third_period != null), retry: $pass.empty_read}]
| {mode:$mode, rows:($rows|length), passes:length, status:tally("status"), terminal:tally("terminal"),
   home_period:tally("home_period"), release:tally("release"), release_outcome:tally("release_outcome"),
   release_token:tally("release_token"), job_selected:tally("job_selected"),
   job_period:tally("job_period"), third_period:tally("third_period"), retry:tally("retry")}
