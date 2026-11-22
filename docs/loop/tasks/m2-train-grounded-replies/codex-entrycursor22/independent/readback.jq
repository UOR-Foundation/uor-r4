def require($ok; $why):
  if $ok then . else error($why) end;

def word: . // 4294967295;
def wrong($pass; $gold):
  first(range(0; ([($pass.reply|length), ($gold|length)] | max)) as $i |
    select($pass.reply[$i] != $gold[$i]) |
    ($pass.steps[$i] // $pass.exhaustion) as $step |
    {index:$i, expected:$gold[$i], actual:$pass.reply[$i],
     action:$step.action, source:$step.source, form:$step.form}) // null;

def physical_pass($context; $number; $wire; $reference; $span):
  . as $pass |
  $wire.prompt as $prompt | ($prompt|length) as $start | ($prompt + .reply) as $tape |
  require(.empty_read == ($number == 1) and .retry_policy == "selective" and
    .reply == [.steps[].emitted] and (.reply|length) <= 48 and (.reply[:-1]|all(. != 1)) and
    (if .terminal == "eos" then .reply[-1] == 1 and .exhaustion == null
     elif .terminal == "cap" then .reply[-1] != 1 and (.reply|length) == 48 and .exhaustion == null
     else .terminal == "exhausted" and .reply[-1] != 1 and .exhaustion != null end);
    $context + ": physical pass, emission, or first EOS") |
  require(all(.steps|to_entries[]; .key as $i | .value |
    .index == $i and .raw[0] == .kind and .raw[14] == (.cursor|word) and
    .raw[16:21] == .entry and .raw[21:23] == [(.source|word),.emitted] and
    .incoming_cursor == (if $i == 0 then null else $pass.steps[$i-1].source end) and
    (.source == null or (.source >= 0 and .source < $start+$i and $tape[.source] == .emitted)) and
    (if .proposal_raw == null then .stock_source == null and .stock_token == null
     else .proposal_raw[14] == (.lookup_cursor|word) and
       .proposal_raw[21:23] == [(.stock_source|word),.stock_token] and
       (.stock_source == null or
         (.stock_source >= 0 and .stock_source < $start+$i and $tape[.stock_source] == .stock_token))
     end));
    $context + ": integer cursor, raw emission, or proposal") |
  require(.exhaustion == null or
    (.exhaustion.index == (.steps|length) and .exhaustion.incoming_cursor == .steps[-1].source);
    $context + ": exhaustion index or incoming cursor") |
  [.miss_events | to_entries[] | select(.value.resolution == "unresolved") | .key] as $unresolved |
  require(.copy_evidence.policy == "both" and .copy_evidence.retry_event_ordinals == $unresolved and
    .unresolved_missed == ($unresolved != []) and .discarded == ($number == 0 and $unresolved != []);
    $context + ": evidence policy or retry disagrees with unresolved events") |
  [$pass.steps[] | select(.action == "job_value_user")] as $entries |
  require(($entries|length) <= 1; $context + ": multiple repeated job value entries") |
  ($entries[0] // null) as $entry_step |
  $span.job_value_start as $entry | $span.job_period as $period |
  .job_copy as $copy |
  require($entry == $wire.job_entry_start and $period > $entry and $period < $start and
    $prompt[$entry-2:$entry] == [1541,435] and $prompt[$period] == 16 and
    ($prompt[$entry:$period] | all(. != 16 and . != 0 and . != 1));
    $context + ": invalid physical job span") |
  require($entry_step == null or
    ($entry_step.kind == 6 and $entry_step.entry == [3,0,0,0,0] and
     $entry_step.source == $entry and $entry_step.attempt_source == $entry and
     $entry_step.emitted == $prompt[$entry] and
     $pass.job_value.event.emitted_step == $entry_step and
     $pass.steps[$entry_step.index-1].action == "job_is_successor" and
     $entry_step.lookup_cursor == $entry_step.incoming_cursor and
     $entry_step.incoming_cursor == $pass.steps[$entry_step.index-1].source);
    $context + ": repeated job value entry provenance") |
  require($copy == null or
    ($entry_step != null and $copy.first_source == $entry and $copy.period_source == $period and
     (if $copy.mode == "direct" then $arm == "direct" and $copy.arm_index == $entry_step.index
      else $copy.mode == "persistent" and $copy.arm_index == $entry_step.index+1 end) and
     ($copy.reads|length) > 0 and
     ($copy.reads|map(.source)) == [range($entry+($copy.arm_index-$entry_step.index);
       $entry+($copy.arm_index-$entry_step.index)+($copy.reads|length))] and
     $copy.reads[-1].source <= $period and
     all($copy.reads[]; . as $read | $pass.steps[$read.index] as $s |
       $read.index == $entry_step.index + $read.source-$entry and
       $read.entry == [3,0,0,0,0] and $s.entry == $read.entry and
       $s.source == $read.source and $s.attempt_source == $read.source and
       $s.emitted == $read.token and $read.token == $prompt[$read.source] and
       (if $read.source == $entry then $s == $entry_step
        else $s.incoming_cursor == $read.source-1 and $s.lookup_cursor == $s.incoming_cursor and
          (if $copy.mode == "persistent" and $read.index == $copy.arm_index
           then $s.action == "job_value_advance" and $s.kind == 7
           else $s.action == "job_value_copy" and $s.kind == 8 end)
        end)) and
     (if $copy.reads[-1].source == $period then
        $copy.release == {index:$copy.reads[-1].index,source:$period,token:16} and
        (($copy.release.index+1) as $next |
        if $pass.steps[$next] != null then
          $copy.next_lookup == $pass.steps[$next] and $copy.next_exhaustion == null and
          $copy.next_lookup.incoming_cursor == $period and
          $copy.next_lookup.lookup_cursor == $period and
          $copy.next_lookup.action != "job_value_copy"
        elif $pass.exhaustion != null then
          $copy.next_exhaustion == $pass.exhaustion and $copy.next_lookup == null and
          $copy.next_exhaustion.incoming_cursor == $period
        else $copy.next_lookup == null and $copy.next_exhaustion == null and $next == 48 and $pass.terminal == "cap" end)
      else $copy.release == null and $copy.next_lookup == null and $copy.next_exhaustion == null end));
    $context + ": noncontiguous physical copy, release, or following lookup") |
  $entry_step.index as $i |
  {
    exact:(.terminal == "eos" and .reply == $reference.gold), terminal, discarded, reply,
    error:wrong($pass; $reference.gold),
    unresolved:[$unresolved[] as $k | .miss_events[$k] | {index,form,slot,failure:.dependency.failure,
      action:.decision.action,source:.decision.attempt_source}],
    resolutions:([.miss_events[].resolution] | group_by(.) | map({kind:.[0],count:length})),
    entry:(if $entry_step == null then null else $entry_step | {index,source,emitted,incoming_cursor,lookup_cursor} end),
    copy:(if $copy == null then null else $copy |
      {mode,arm_index,first_source,period_source,reads,release,
       next_lookup:(.next_lookup|if . == null then . else {index,action,source,incoming_cursor,lookup_cursor,form,emitted} end),
       next_exhaustion:(.next_exhaustion|if . == null then . else {index,form,incoming_cursor,lookup_cursor} end)}
      end),
    after_entry:(if $i == null then null else
      $pass.steps[$i+1] | if . == null then null else
        {index,action,source,emitted,incoming_cursor,lookup_cursor,stock_source,stock_token,proposal_raw}
      end end)
  };

INDEX($packet[0].rows[]; .id) as $wire |
INDEX($gold[0][]; .id) as $refs |
INDEX($spans[0][]; .id) as $bounds |
require(length == ($wire|length) and length == ($refs|length) and length == ($bounds|length) and
  (map(.id)|unique|length) == length; "raw row census or assessor join") |
sort_by(.id)[] |
. as $row | .id as $id |
$wire[$id] as $w | $refs[$id] as $g | $bounds[$id] as $s |
.baseline as $returned |
require($w != null and $g != null and $s != null and .prompt == $w.prompt;
  $id + ": raw prompt differs") |
[ $returned.passes | to_entries[] |
  .key as $i | .value | physical_pass($id + " " + $arm + " " + $state + " pass " + ($i|tostring); $i; $w; $g; $s) ] as $passes |
require(($passes|length) == (if $passes[0].discarded then 2 else 1 end) and
  $returned.empty_read_retry == $passes[0].discarded and
  ($passes[-1].discarded|not) and $returned.reply == $returned.passes[-1].reply and
  $returned.steps == $returned.passes[-1].steps;
  $id + ": actual retry or retained pass differs") |
{id,ending:$g.ending,intent:$g.intent,pair:$g.pair,assignment:$g.assignment,wording:$g.wording,
 state:$state,arm:$arm,matched:($state == (if $g.intent == "stop" then "nothing" else "home" end)),
 retried:$returned.empty_read_retry,passes:$passes}
