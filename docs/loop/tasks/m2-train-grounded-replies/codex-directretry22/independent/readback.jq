def need($ok; $reason): if $ok then . else error($reason) end;
def absent: . // 4294967295;
def ordinals(f): [.miss_events | to_entries[] | select(.value | f) | .key];
def physical:
  del(.direct_retry_evidence,.discarded,.unresolved_missed,.copy_evidence.retry_event_ordinals,
      .miss_events[].resolution);

def failed_pair($miss; $prompt; $reply):
  $miss.dependency as $d | $miss.entry as $entry | ($prompt|length) as $start |
  ($start-1-$entry[1]) as $anchor |
  ($prompt+$reply[:$miss.index]) as $tape |
  ([0,($tape|length)-192,($tape|rindex(0))]|max) as $floor |
  $d.kind == "pointer_stand" and $d.stand_by == "pair" and $d.failure == "no_bound_stand" and
  $d.start == $start and $d.anchor == $anchor and $d.floor == $floor and
  $d.anchor_token == $prompt[$anchor] and $d.preceding_token == $prompt[$anchor-1] and
  $entry[2] == $d.reach and $entry[3] == 0 and ($d.wide|not) and $entry[4] == $d.before and
  $miss.right >= 2 and $miss.wrong == 0 and
  all(range($d.floor;$anchor-$d.reach); . as $i |
    $prompt[$i] != $d.anchor_token or $prompt[$i+$d.reach-1] != $d.before);

def first_difference($pass; $gold):
  first(range(0; ([($pass.reply|length), ($gold|length)]|max)) as $i |
    select($pass.reply[$i] != $gold[$i]) |
    ($pass.steps[$i] // $pass.exhaustion) as $step |
    {index:$i, expected:$gold[$i], actual:$pass.reply[$i], action:$step.action,
     form:$step.form, source:$step.source}) // null;

def check_pass($row; $span; $number; $label):
  . as $p | $row.prompt as $prompt | ($prompt|length) as $start | ($prompt + .reply) as $tape |
  need(.empty_read == ($number == 1) and .retry_policy == "selective" and
       .reply == [.steps[].emitted] and (.reply|length) <= 48 and (.reply[:-1]|all(. != 1)) and
       (if .terminal == "eos" then .reply[-1] == 1 and .exhaustion == null
        elif .terminal == "cap" then .reply[-1] != 1 and (.reply|length) == 48 and .exhaustion == null
        else .terminal == "exhausted" and .reply[-1] != 1 and .exhaustion != null end);
       $label + ": physical sequence or EOS") |
  need(all(.steps|to_entries[]; .key as $i | .value |
       .index == $i and .raw[0] == .kind and .raw[14] == (.cursor|absent) and
       .raw[16:21] == .entry and .raw[21:23] == [(.source|absent),.emitted] and
       .incoming_cursor == (if $i == 0 then null else $p.steps[$i-1].source end) and
       (.source == null or (.source >= 0 and .source < $start+$i and $tape[.source] == .emitted)) and
       (if .proposal_raw == null then .stock_source == null and .stock_token == null else
        .proposal_raw[14] == (.lookup_cursor|absent) and
        .proposal_raw[21:23] == [(.stock_source|absent),.stock_token] and
        (.stock_source == null or (.stock_source >= 0 and .stock_source < $start+$i and
                                    $tape[.stock_source] == .stock_token)) end)) and
       (.exhaustion == null or (.exhaustion.index == (.steps|length) and
                                 .exhaustion.incoming_cursor == .steps[-1].source));
       $label + ": physical step, cursor or native proposal") |
  ($span.job_value_start) as $entry | ($span.job_period) as $period |
  need($entry == $row.job_entry_start and $entry >= 2 and $period > $entry and
       $period < $span.assistant_reply_range[0]-6 and
       $prompt[$entry-2:$entry] == [1541,435] and $prompt[$period] == 16 and
       ($prompt[$entry:$period]|all(. != 0 and . != 1 and . != 16)); $label + ": original job span") |
  need(.job_copy.mode != "direct" or (.job_copy as $copy |
       $copy.first_source == $entry and $copy.period_source == $period and
       ($copy.reads|length) > 0 and ($copy.reads|map(.source)) == [range($entry;$copy.reads[-1].source+1)] and
       $copy.reads[-1].source <= $period and
       all($copy.reads[]; . as $read | $p.steps[$read.index] as $s |
         $read.index == $copy.arm_index + $read.source - $entry and
         $read.entry == [3,0,0,0,0] and $s.entry == $read.entry and
         $read.source == $s.source and $s.attempt_source == $s.source and
         $read.token == $s.emitted and $read.token == $prompt[$read.source] and
         $s.lookup_cursor == $s.incoming_cursor and
         (if $read.source == $entry then
            $s.kind == 6 and $s.action == "job_value_user" and
            $p.steps[$read.index-1].action == "job_is_successor"
          else $s.incoming_cursor == $read.source-1 and
            (($s.kind == 7 and $s.action == "job_value_advance") or
             ($s.kind == 8 and $s.action == "job_value_copy")) end)) and
       (if $copy.reads[-1].source == $period then
          $copy.release == {index:$copy.reads[-1].index,source:$period,token:16} and
          (($copy.release.index+1) as $next |
          if $p.steps[$next] != null then
            $copy.next_lookup == $p.steps[$next] and $copy.next_exhaustion == null and
            $copy.next_lookup.incoming_cursor == $period and $copy.next_lookup.lookup_cursor == $period and
            $copy.next_lookup.action != "job_value_copy"
          elif $p.exhaustion != null then
            $copy.next_lookup == null and $copy.next_exhaustion == $p.exhaustion and
            $copy.next_exhaustion.incoming_cursor == $period
          else $copy.next_lookup == null and $copy.next_exhaustion == null and $p.terminal == "cap" end)
        else $copy.release == null and $copy.next_lookup == null and $copy.next_exhaustion == null end));
       $label + ": direct cursor path, period release or next lookup") |
  ordinals(.resolution == "unresolved") as $unresolved |
  need(.copy_evidence.policy == "both" and
       (if .direct_retry_evidence == null then .copy_evidence.retry_event_ordinals == $unresolved
        else .direct_retry_evidence.retry_event_ordinals == $unresolved end) and
       .unresolved_missed == ($unresolved != []) and .discarded == ($number == 0 and $unresolved != []);
       $label + ": selective retry dependency accounting");

def check_replacement($old; $row; $span; $policy; $label):
  . as $p |
  need(physical == ($old|physical) and .copy_evidence == $old.copy_evidence;
       $label + ": evidence changed a physical pass or inherited evidence decision") |
  .direct_retry_evidence as $proof |
  need($proof.policy == $policy; $label + ": wrong evidence arm") |
  ordinals(.resolution == "form_alternative") as $form |
  ordinals(.resolution == "direct_advance_alternative") as $advance |
  need((if $proof.form.outcome == "accepted" then [$proof.form.candidate_event] else [] end) == $form and
       ([$proof.advance[] | select(.outcome == "accepted") | .candidate_event]|sort) == $advance and
       (if $policy == "form" then $advance == [] elif $policy == "advance" then $form == [] else true end);
       $label + ": receipt, event, or factorial arm mismatch") |
  need(all(.miss_events|to_entries[]; .key as $i | .value.resolution as $resolution |
       $resolution == $old.miss_events[$i].resolution or
       ($old.miss_events[$i].resolution == "unresolved" and
        ($resolution == "form_alternative" or $resolution == "direct_advance_alternative")));
       $label + ": initial evidence changed or unrelated miss removed") |
  need(all($form[]; $p.miss_events[.] as $miss | $proof.form as $alternative | $p.steps[1] as $literal |
       $p.steps[0].emitted == 2997 and $literal.index == 1 and $literal.form == 9 and
       $literal.kind == 0 and $literal.entry == [1,0,0,0,1541] and
       $literal.source == null and $literal.attempt_source == null and $literal.raw[21:23] == [4294967295,1541] and
       $literal.raw == $literal.proposal_raw and $literal.raw == $miss.decision.raw and
       $miss.decision.proposal_raw == $literal.raw and $miss.index == $alternative.index and
       $miss.index == 1 and $miss.form == 123 and $miss.form_index == 3 and $miss.tier == "own" and
       $miss.slot == 0 and $miss.rank == 0 and $miss.entry == [2,0,2,0,1085] and
       $miss.tail == 4294967295 and ($miss.empty|not) and ($p.empty_read|not) and
       failed_pair($miss;$row.prompt;$p.reply) and $miss.history == $literal.raw[6:14] and
       $miss.decision.witness == null and $miss.decision.attempt_source == null and
       $alternative.read_entry == [3,0,0,0,0] and $alternative.declaration_value_source == $span.job_value_start and
       $alternative.source == $alternative.declaration_value_source-2 and
       $alternative.source >= 5 and $alternative.source < $span.assistant_reply_range[0]-6 and
       $row.prompt[:$alternative.declaration_value_source] == [0,55,2728,28,2496,280,456,275,349,1541,435] and
       $row.prompt[$alternative.source:$alternative.declaration_value_source] == [$alternative.token,435] and
       $alternative.token == 1541 and
       $alternative.winner_source == null and $alternative.winner_token == $literal.emitted);
       $label + ": form proof addresses, literal, or failed row do not match") |
  need(all($advance[]; . as $ordinal | $p.miss_events[$ordinal] as $miss |
       ($proof.advance[] | select(.candidate_event == $ordinal)) as $alternative |
       $p.steps[$miss.index] as $emission | $p.job_copy as $copy |
       $copy.mode == "direct" and $copy.release.source == $span.job_period and $miss.index == $alternative.index and
       $emission.action == "job_value_copy" and $emission.kind == 8 and $emission.entry == [3,0,0,0,0] and
       $miss.decision.raw == $emission.raw and $miss.decision.proposal_raw == $emission.proposal_raw and
       $miss.decision.incoming_cursor == $alternative.incoming_cursor and
       $miss.decision.lookup_cursor == $alternative.incoming_cursor and
       $miss.decision.attempt_source == $alternative.source and $alternative.source == $emission.source and
       $alternative.source > $span.job_value_start and $alternative.source <= $span.job_period and
       $alternative.incoming_cursor == $alternative.source-1 and $emission.emitted == $alternative.token and
       any($copy.reads[]; .index == $alternative.index and .source == $alternative.source and .token == $alternative.token) and
       $miss.form == 1223 and $miss.form_index == 0 and $miss.tier == "shared" and $miss.tail == 4294967294 and
       $miss.slot == 0 and $miss.rank == 0 and $miss.history == $emission.proposal_raw[6:14] and
       $miss.decision.witness.origin == "selected_row" and $miss.decision.witness.entry == [4,0,0,0,0] and
       $miss.decision.witness.history == $miss.history and $miss.decision.witness.form == $miss.form and
       $miss.decision.witness.form_index == $miss.form_index and
       $miss.decision.witness.tail == $miss.tail and $miss.decision.witness.empty == $miss.empty and
       $miss.decision.witness.right >= ([$miss.decision.witness.minimum_right,2]|max) and
       $miss.decision.witness.wrong == 0 and
       $miss.decision.witness.source == $emission.stock_source and $miss.decision.witness.token == $emission.stock_token and
       (if $p.empty_read then $miss.entry == [2,7,2,0,435] and $miss.decision.witness.rank == 3 and
          $miss.decision.witness.slot == 3 and $miss.dependency.before == 435
        else $miss.entry == [2,7,4,0,268] and $miss.decision.witness.rank == 5 and
          $miss.decision.witness.slot == 5 and $miss.dependency.before == 268 end) and
       failed_pair($miss;$row.prompt;$p.reply));
       $label + ": direct proof or original miss disagrees");

def score_pass($ref):
  . as $p |
  {exact:(.terminal == "eos" and .reply == $ref.gold), terminal, reply,
   first_wrong:first_difference($p;$ref.gold), discarded,
   form_resolved:(ordinals(.resolution == "form_alternative")|length),
   advance_resolved:(ordinals(.resolution == "direct_advance_alternative")|length),
   unresolved:[.miss_events[]|select(.resolution == "unresolved")|
     {index,form,slot,tier,entry,failure:.dependency.failure,action:.decision.action,
      incoming_cursor:.decision.incoming_cursor,source:.decision.attempt_source}]};

INDEX($packet[0].rows[];.id) as $wire | INDEX($gold[0][];.id) as $refs |
INDEX($spans[0][];.id) as $bounds | INDEX($prior[0][];.id) as $frozen |
need(length == ($wire|length) and length == ($refs|length) and length == ($bounds|length) and
     length == ($frozen|length) and length == (map(.id)|unique|length); "missing or duplicate raw or assessment rows") |
sort_by(.id)[] |
.id as $id | ($id + " " + $arm + " " + $state) as $label |
$wire[$id] as $w | $refs[$id] as $g | $bounds[$id] as $span | $frozen[$id].baseline as $old |
need($w != null and $g != null and $span != null and $old != null and
     .prompt == $w.prompt and .prompt == $frozen[$id].prompt; $label + ": raw prompt differs") |
.baseline |
need((.passes|length) == (if .passes[0].discarded then 2 else 1 end) and
     .empty_read_retry == .passes[0].discarded and (.passes[-1].discarded|not) and
     .reply == .passes[-1].reply and .steps == .passes[-1].steps;
     $label + ": actual retry selection or returned physical pass") |
need(if $arm == "baseline" then . == $old else
      .form_route == $old.form_route and (.passes|length) <= ($old.passes|length) end;
     $label + ": predecessor baseline identity or newly introduced retry") |
. as $retained |
[.passes | to_entries[] | .key as $i | .value |
  check_pass($w;$span;$i;$label) |
  (if $arm == "baseline" then . else check_replacement($old.passes[$i];$w;$span;$arm;$label) end) |
  score_pass($g)] as $passes |
{id:$id, ending:$g.ending, intent:$g.intent, pair:$g.pair, assignment:$g.assignment, wording:$g.wording,
 state:$state, arm:$arm, matched:($state == (if $g.intent == "stop" then "nothing" else "home" end)),
 retried:$retained.empty_read_retry,passes:$passes}
