def strip:
  .passes |= map(del(.third_job_action_receipt));
def prefix($p; $b):
  $p.steps[:$b];
def release($p; $b; $span):
  $p.job_value_entry_receipt as $entry
  | $p.steps[$b-1] as $period
  | ($entry.selected_span == $span and $entry.status == "selected"
     and $entry.arm == "job" and $entry.lookups[-2].release_armed
     and $entry.lookups[-2].emitted == 16 and $entry.lookups[-2].source == $span[1]
     and $period.emitted == 16 and $period.source == $span[1]
     and $period.active_before == $span[1] - 1 and $period.active_after == null
     and $period.release_armed
     and [$p.steps[$entry.index:$b][].source] == [range($span[0]; $span[1]+1)]);
def choice($p; $a; $form; $token; $action):
  $p.third_job_action_receipt as $r
  | $p.steps[$r.index] as $step
  | ($r.arm == $a and $r.selected_lookup.winner.form == $form
     and $r.selected_lookup.winner.token == $token
     and $r.selected_lookup.winner.entry == [1,0,0,0,$token]
     and $r.selected.form == $form and $r.selected.token == $token
     and $r.selected.entry == [1,0,0,0,$token]
     and $r.selected.own_row and $r.selected.source == null
     and $r.selected_row_origin == "diagnostic-overlay"
     and $r.emitted == $token and $r.source == null and $r.action == $action
     and $r.raw == $step.raw and $step.raw[0] == 0 and $step.raw[2] == $form
     and $step.raw[16:21] == [1,0,0,0,$token]
     and $step.raw[21] == 4294967295 and $step.emitted == $token
     and $step.active_before == null and $step.active_after == null
     and $step.release_pending and ($step.release_armed|not));
def ordinary($r; $previous):
  $previous.job_value_entry_receipt.lookups[-1] as $prior
  | ($r.ordinary | .index == $prior.index and .effective_forms == $prior.effective_forms
                   and .held_winner == $prior.held_winner
                   and .ladder_winner == $prior.ladder_winner
                   and .candidate_address == $prior.candidate_address
                   and .candidate_token == $prior.candidate_token
                   and .native_next == $prior.native_next);
def miss_origins($p; $b):
  [$p.miss_events[] | select(.index <= $b) | del(.decision,.resolution,.certificate)];
def next_native($p):
  $p.third_job_action_receipt as $r
  | ($p.steps[$r.index+1] != null
     and $r.next_step == $p.steps[$r.index+1]
     and $r.next_lookup.index == $r.index+1
     and $r.next_lookup.raw == $r.next_step.raw
     and $r.next_lookup.effective_forms == $r.ordinary.effective_forms
     and $r.next_step.incoming_cursor == null
     and ($r.next_step.release_pending|not)
     and $r.next_step.active_before == null
     and $r.next_step.active_after == null
     and ($r.next_lookup.held_winner != null or $r.next_lookup.ladder_winner != null));

($base[0].rows | INDEX(.id)) as $baseline
| ($stop[0].rows | INDEX(.id)) as $stops
| ($home[0].rows | INDEX(.id)) as $homes
| [$native[0].rows[] | . as $row | $baseline[$row.id] as $before
   | $stops[$row.id] as $stoprow | $homes[$row.id] as $homerow
   | $row.passes[0] as $n | $stoprow.passes[0] as $s | $homerow.passes[0] as $h
   | if $before.passes[0].post_home_receipt.pending == "stop" then
       {id:$row.id, previous_stop:true, pass:(
         all([$row,$stoprow,$homerow][]; strip == $before and
           all(.passes[]; .third_job_action_receipt == null))
         and $n.terminal == "eos"
       )}
     else
       $n.third_job_action_receipt as $r | $r.index as $b | $r.job_span as $span
       | $s.third_job_action_receipt as $sr | $h.third_job_action_receipt as $hr
       | {id:$row.id, previous_stop:false, boundary:$b, entry:$r.entry_index,
          native_token:$r.emitted, home_token:$hr.emitted, home_terminal:$h.terminal,
          native_after_home: ($r.emitted == 617 and $r.source == null),
          pass:(
            all([$row,$stoprow,$homerow][]; (.passes|length) == 1)
            and $r.arm=="native" and $r.selected_lookup==null and $r.placements==[]
            and $r.raw == $n.steps[$b].raw
            and all([$n,$s,$h][]; prefix(.;$b) == prefix($before.passes[0];$b) and release(.;$b;$span))
            and all([$r,$sr,$hr][];
                  .index == $b and .entry_index == $n.job_value_entry_receipt.index
                  and .period_index == $b-1 and .period_source == $span[1]
                  and .job_span == $span and .decision.release_pending
                  and (.decision.release_consumed|not)
                  and .decision.incoming_cursor == $span[1] and .decision.lookup_cursor == $span[1]
                  and ordinary(.;$before.passes[0]))
            and miss_origins($n;$b) == miss_origins($s;$b)
            and miss_origins($n;$b) == miss_origins($h;$b)
            and $sr.placements == $hr.placements
            and [$hr.placements[] | [.form,.entry,.right,.wrong,.status]] ==
              [[1223,[1,0,0,0,1],2,0,"installed"],[1553,[1,0,0,0,617],2,0,"installed"]]
            and choice($s;"stop";1223;1;"native_eos")
            and $sr.terminal == "eos" and $sr.next_step == null and $sr.next_lookup == null
            and $s.terminal == "eos" and ($s.steps|length) == $b+1
            and choice($h;"home";1553;617;"released")
            and $hr.terminal == null and next_native($h)
            and (if $r.emitted == 617 and $r.source == null then
              $n.steps[$b+1:] == $h.steps[$b+1:]
              and $n.terminal == $h.terminal
              and $r.next_lookup == $hr.next_lookup
              else true end)
          )}
     end]
