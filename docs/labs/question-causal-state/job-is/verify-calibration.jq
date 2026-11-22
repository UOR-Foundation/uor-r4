def pair($before; $after; $arm; $prompt):
  $before.job_is.event as $n
  | $after.job_is.event as $c
  | if $n == null then
      if $c == null and ($before|del(.job_is)) == ($after|del(.job_is))
      then {status:"off_boundary"} else error("off-boundary divergence") end
    else
      $n.index as $i
      | if $c == null
           or (($n|del(.supplied,.status)) != ($c|del(.supplied,.status)))
           or $before.steps[:$i] != $after.steps[:$i]
        then error("prefix or native lookup diverged")
        elif $c.status == "supplied" then
          $after.steps[$i] as $step
          | if $n.status != "native"
              or $c.job_source != (($prompt|length)+1)
              or $c.incoming_cursor != $c.job_source
              or $c.lookup_cursor != $c.job_source
              or $after.steps[$i-1].source != $c.job_source
              or $after.reply[1] != $c.job_token
              or $step.proposal_raw != $before.steps[$i].proposal_raw
              or $step.source != $c.supplied.source
              or $step.entry != $c.supplied.entry
              or $step.emitted != $c.supplied.token
              or (($after.steps|length) > ($i+1) and $after.steps[$i+1].incoming_cursor != $step.source)
              or (if $arm == "successor" then
                    $step.kind != 5 or $step.action != "job_is_successor"
                    or $step.source != ($c.job_source+1)
                    or $step.emitted != $after.reply[2]
                  else
                    $step.action != "job_is_literal" or $step.source != null
                    or $c.supplied != $c.literal or $c.literal.slot == null or $c.literal.rank == null
                  end)
            then error("served replacement identity mismatch")
            else {status:$c.status,index:$i,normal:$n.normal,supplied:$c.supplied,terminal:$after.terminal}
            end
        elif ($before|del(.job_is)) == ($after|del(.job_is))
          then {status:$c.status}
        else error("miss changed the writer result")
        end
    end;

[range($native[0]|length) as $r
 | $native[0][$r] as $row
 | {id:$row.id,arms:([
     {mode:"successor",runs:$successor[0]},
     {mode:"literal",runs:$literal[0]}
   ]
   | map(
       .mode as $mode | .runs[$r] as $changed
       | if $row.id != $changed.id or $row.prompt != $changed.prompt
         then error("row identity mismatch") else {
           mode:$mode, rounds:[
             range($changed.baseline.passes|length) as $p
             | $changed.baseline.passes[$p] as $pass
             | if $row.baseline.passes[$p] == null then
                 {status:"unpaired_added_retry",terminal:$pass.terminal}
               else
                 pair($row.baseline.passes[$p]; $pass; $mode; $row.prompt)
               end
           ],
           removed_retry: (($row.baseline.passes|length) > ($changed.baseline.passes|length))
         } end
     ))}
 ]
 | if any(.[] | .arms[] | .rounds[]; .status == "supplied")
   then .
   else error("vacuous historical check")
   end
