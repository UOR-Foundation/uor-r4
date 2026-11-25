def check($predicate; $description):
  if $predicate then true else error($case + ": " + $description) end;

def without_receipts:
  (.turns[].question_reader_trace) |= (
    if .selection.address_comparison? then
      .selection = {home_release: .selection.address_comparison.action}
    else . end
    | del(.first[].first_job_anchor, .first[].repeat_successor,
          .retry[]?.first_job_anchor, .retry[]?.repeat_successor)
    | if .home_release_no_read? then
        (.home_release_no_read.first, .home_release_no_read.retry) |=
          (if . == null then null else
             del(.first_job_anchor, .repeat_successor) | if length == 0 then null else . end
           end)
        | if [.home_release_no_read[]] == [null, null] then del(.home_release_no_read) else . end
      else . end
  );

def phase_words($trace; $phase): $trace[$phase] | map(.words);

def late($trace; $phase):
  ([$trace[$phase][]? | .repeat_successor // empty]
     + [$trace.home_release_no_read[$phase].repeat_successor // empty]);

def opening($trace; $phase; $offset):
  $trace[$phase][$offset].home_release_action;

def role_sources($turn; $ref):
  ($turn.prompt_ids | length) as $start
  | ($start - ($ref.second_suffix | length)) as $suffix_start
  | ($turn.question_reader_trace.role_acquisition.question.end - 1) as $question
  | ($suffix_start + $ref.units[0].source_start - 2) as $declaration
  | ($ref.units[0].opener[1]) as $id
  | ($turn.prompt_ids | .[$suffix_start:$start]) as $suffix
  | check($suffix == $ref.second_suffix and $turn.prompt_ids[$question] == $id
          and $turn.prompt_ids[$declaration] == $id and $question > $declaration;
          "sealed suffix or independent candidate addresses disagree")
  | {question: $question, declaration: $declaration, id: $id};

def early($turn; $signed; $ref; $early; $late):
  $turn.question_reader_trace as $trace
  | $signed.question_reader_trace as $base
  | if $case == "old-exact" then
      check(($turn.reply_ids == $signed.reply_ids and $turn.stop == "eos")
        and ([ $trace.first[1].first_job_anchor, $trace.retry[1].first_job_anchor ]
             | map(select(. != null)) | length > 0 and all(.[]; .decision == "refused"))
        and (late($trace; "first") + late($trace; "retry") | length == 0);
        "old exact EOS or absence of a witnessed intervention changed")
    else
      role_sources($signed; $ref) as $sources
      | (if $ref.order == 0 then "question" else "declaration" end) as $natural
      | (if $early == "native" then $natural else $early end) as $target
      | all(["first", "retry"][]; . as $phase | if $trace[$phase] == null then
         check($phase == "retry"; "first attempt is missing")
        else
         phase_words($trace; $phase) as $words
         | phase_words($base; $phase) as $old
         | $trace[$phase][1].first_job_anchor as $receipt
         | check(($words[0] == $old[0]) and ($words[1][:21] == $old[1][:21])
                 and ($words[1][22] == $old[1][22] and $words[1][22] == $sources.id)
                 and ($words[2][6:14] == $old[2][6:14]);
                   "\($early)/\($late) \($phase) changed prefix, form/slot, token, or history address")
         and check($words[1][21] == $sources[$target] and $words[2][14] == $sources[$target]
                   and $receipt.question.source == $sources.question
                   and $receipt.declaration.source == $sources.declaration
                   and $receipt.question.role == "question"
                   and $receipt.declaration.role == "declaration"
                   and $receipt.native_role == $natural and $receipt.selected_role == $target
                   and $receipt.ordinary.source == $old[1][21]
                   and $receipt.native.source == $old[1][21]
                   and $receipt.selected_source == $words[1][21]
                   and $receipt.emitted_id == $sources.id
                   and $trace[$phase][1].effective_read.source == $words[1][21]
                   and $receipt.decision == (if $target == $natural then "unchanged" else "changed" end);
                     "\($early)/\($late) \($phase) source did not cross the required physical address")
         and check(([$trace[$phase][] | select(has("first_job_anchor"))] | length) == 1;
                     "\($early)/\($late) \($phase) anchor repeated")
        end
      )
    end;

def observed_late($turn; $ref; $policy; $phase):
  $turn.question_reader_trace as $trace
  | ($turn.prompt_ids | length) as $start
  | ($start - ($ref.second_suffix | length)) as $suffix_start
  | ($trace[$phase] // []) as $steps
  | ($steps | map(.words[22])) as $ids
  | late($trace; $phase) as $events
  | check(($events | length) <= 1; "\($policy) \($phase) consumed multiple successor opportunities")
    and all($events[]; . as $event
      | ($event.opener_output - $start) as $opener_offset
      | ($event.output - $start) as $emitted_offset
      | opening($trace; $phase; $opener_offset) as $release
      | check($event.policy == $policy and $event.release == $release.release
              and $release.decision == "selected" and $release.action == "repeat"
              and $release.provenance.kind == "current_attempt_generated_job_opening"
              and $event.opener == $release.selected and $event.opener.source == $start
              and $steps[$opener_offset].words[21] == $start
              and $steps[$opener_offset].words[22] == $event.opener.token
              and $event.opener.token == $ids[0] and $event.generated_successor_token == $ids[1]
              and $emitted_offset == $opener_offset + 1;
                "\($policy) \($phase) event did not follow a selected physical opener")
      and (if $policy == "generated" then
        check($event.decision == "selected" and $event.reason == null
              and $event.proposed.anchor == $start and $event.proposed.anchor_token == $ids[0]
              and $event.proposed.successor == $event.selected and $event.selected == $event.emitted
              and $event.selected.source == $start + 1 and $event.selected.token == $ids[1]
              and $event.emitted_output == $event.output
              and $steps[$emitted_offset].words[14] == $start
              and $steps[$emitted_offset].words[16:21] == [6,0,0,0,0]
              and $steps[$emitted_offset].words[21:23] == [$start + 1, $ids[1]];
              "\($phase) generated read did not name the current attempt's next address")
      elif $policy == "wrong_user" then
        $event.proposed.anchor as $rival
        | check($event.decision == "refused" and $event.reason == "wrong_anchor"
                and $rival >= $suffix_start + 4 and $rival + 1 < $start - 6
                and $event.proposed.anchor_token == $ids[0]
                and $event.proposed.successor.token == $ids[1]
                and $event.proposed.successor.source == $rival + 1
                and $turn.prompt_ids[$rival:$rival + 2] == $ids[0:2]
                and $event.selected == null and $event.emitted == $event.native;
                "\($phase) negative did not refuse a distinct equal-ID current-user address")
      else
        check($event.decision == "native" and $event.proposed == null and $event.selected == null
              and $event.emitted == $event.native; "\($phase) native consulted a successor override")
      end)
      and (if $event.emitted == null then
        check($event.emitted_output == null and $emitted_offset == ($steps | length)
              and $trace.home_release_no_read[$phase].repeat_successor == $event;
                "\($policy) \($phase) exhaustion has no terminal receipt")
      else
        check($steps[$emitted_offset].words[22] == $event.emitted.token;
                "\($policy) \($phase) emitted evidence disagrees with the raw word")
      end)
    );

. as $all | $refs[0] as $ref | $signed[0] as $baseline | $baseline.turns[1] as $old
| ($all | map(. as $row | .turns[1].question_reader_trace.selection.address_comparison
    | {key: (.first_job + "/" + .successor), value: $row}) | from_entries) as $arms
| ["native", "question", "declaration"] as $early
| ["native", "generated", "wrong_user"] as $late
| check(($arms | length) == 9 and ($all | length) == 9; "missing or duplicate mode")
  and check(($arms["native/native"] | without_receipts) == $baseline;
            "native/native diverged from the signed correct-action record")
  and all($early[]; . as $e | all($late[]; . as $l
    | $arms[$e + "/" + $l] as $run
    | check(($run.turns | length) == 2 and $run.turns[1].prompt_ids == $old.prompt_ids
            and ($run | without_receipts | .turns[0]) == $baseline.turns[0];
              "\($e)/\($l) changed actual prior conversation or prompt")
    and early($run.turns[1]; $old; $ref; $e; $l)
    and (if $e == (if $ref.order == 0 then "question" else "declaration" end) then
      check(($run | without_receipts) == ($arms["native/" + $l] | without_receipts);
              "\($e)/\($l) natural-direction control differs from native early")
    else true end)
    and (if $l == "wrong_user" then
      check(($run | without_receipts) == ($arms[$e + "/native"] | without_receipts);
              "\($e)/\($l) rejected source changed raw output")
    else true end)
    and (if $case == "old-exact" then true else
      all(["first", "retry"][]; . as $phase | observed_late($run.turns[1]; $ref; $l; $phase))
    end)
  ))
  and (if $case == "job-repeat" then
    all(["native", "question"][]; . as $e | all(["first", "retry"][]; . as $phase
      | $arms[$e + "/native"].turns[1].question_reader_trace as $n
      | $arms[$e + "/wrong_user"].turns[1].question_reader_trace as $w
      | $arms[$e + "/generated"].turns[1].question_reader_trace as $g
      | check((late($n; $phase) | length) == 1 and (late($w; $phase) | length) == 1
            and (late($g; $phase) | length) == 1
            and $n.home_release_no_read[$phase].repeat_successor.decision == "native"
            and $w.home_release_no_read[$phase].repeat_successor.reason == "wrong_anchor"
            and $w.home_release_no_read[$phase].repeat_successor.emitted == null
            and (late($g; $phase)[0].selected != null)
            and ($w[$phase] | map(.words)) == ($n[$phase] | map(.words))
            and ($g[$phase][0:($n[$phase] | length)] | map(.words)) == ($n[$phase] | map(.words));
            "\($e) \($phase) missing signed exhaustion, true recovery, or explicit no-read refusal")
    ))
  elif $case == "home-repeat" then
    $arms["native/native"].turns[1] as $run
    | $run.question_reader_trace as $trace
    | ($run.prompt_ids | length) - ($ref.second_suffix | length) as $suffix
    | late($trace; "first")[0] as $malformed
    | check($trace.first[2].words[22] != $ref.expected[2]
            and (late($trace; "first") | length) == 1
            and $malformed.release.job.origin.source != $suffix + $ref.units[0].source_start
            and $malformed.release.job.origin.period != $suffix + $ref.units[0].source_period
            and $malformed.release.home.origin.source == $suffix + $ref.units[1].source_start
            and (late($trace; "retry") | length) == 0;
            "known malformed job prefix or late supplied action disappeared from native readback")
  else true end)
| if . then {
    case: $case, id: $ref.id, signed_native_identity: true,
    arms: [$arms | to_entries[] | {mode: .key, stop: .value.turns[1].stop,
      attempts: [.value.turns[1].question_reader_trace as $t | ["first", "retry"][] as $p
        | select($t[$p] != null) | {phase: $p, steps: ($t[$p] | length),
          early: $t[$p][1].first_job_anchor, late: late($t; $p)}]}]
  } else error($case + ": failed control") end
