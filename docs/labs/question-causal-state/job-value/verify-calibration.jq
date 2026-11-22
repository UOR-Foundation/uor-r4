def equal_before($prior; $changed; $index):
  $changed.reply[:$index] == $prior.reply[:$index]
  and $changed.steps[:$index] == $prior.steps[:$index];

def check_pass($id; $native; $pass; $mode):
  $pass.job_value.event as $event
  | if $event == null then true
    elif $event.status != "supplied" then $event.supplied == null
    else
      $event.index as $i
      | $pass.steps[$i] as $step
      | $pass.steps[$i + 1] as $next
      | ($pass.job_is.event.index + 1 == $i)
        and ($pass.steps[$i - 1].action == "job_is_successor")
        and ($pass.steps[$i - 1].source == $event.is_source)
        and ($step.incoming_cursor == $event.is_source)
        and ($step.lookup_cursor == $event.is_source)
        and ($step.action == ("job_value_" + $mode))
        and ($step.source == $event[$mode].source)
        and ($step.emitted == $event[$mode].token)
        and ($step.entry == $event[$mode].entry and $step.kind == 6)
        and ($step == $event.emitted_step)
        and ($next == $event.next_lookup)
        and ($next == null or $next.incoming_cursor == $step.source)
        and ($event.next_exhaustion == null or $event.next_exhaustion.incoming_cursor == $step.source)
        and ($native == null or
          (equal_before($native; $pass; $i) and $step.proposal_raw == $native.steps[$i].proposal_raw))
    end
  | if . then true else error($id + " " + $mode + " inconsistent target trace") end;

def summary($n; $rows; $mode):
  reduce range($n|length) as $i (
    {supplied:0, unavailable:0, unarmed:0, added_passes:0, removed_passes:0};
    $n[$i].baseline.passes as $np
    | $rows[$i].baseline.passes as $tp
    | if $n[$i].id != $rows[$i].id then error("row order drift") else . end
    | .removed_passes += ([($np|length) - ($tp|length), 0]|max)
    | .added_passes += ([($tp|length) - ($np|length), 0]|max)
    | reduce range($tp|length) as $p (.;
        if check_pass($rows[$i].id; $np[$p]; $tp[$p]; $mode) then
          $tp[$p].job_value.event as $e
          | if $e == null then .unarmed += 1
            elif $e.status == "supplied" then .supplied += 1
            else .unavailable += 1
            end
        else error("unreachable") end)
  );

$native[0] as $n
| if ($n|length) == ($assistant[0]|length) and ($n|length) == ($user[0]|length) then
    {rows:($n|length), assistant:summary($n;$assistant[0];"assistant"), user:summary($n;$user[0];"user")}
  else error("row count drift") end
| if .assistant.supplied > 0 and .user.supplied > 0 then . else error("target supply never reached") end
