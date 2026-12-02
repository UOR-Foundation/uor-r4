include "raw";
include "events";

def words: [.turns[]|{prompt_ids,reply_ids,stop,
  first:[.question_reader_trace.first[].words],
  retry:(if .question_reader_trace.retry==null then null else [.question_reader_trace.retry[].words] end)}];
def mutate_home_preamble($lane;$event;$prompt):
  ($event.expected_home_source-($prompt|length)) as $opener |
  $event.at as $release |
  ($lane | .ids[$opener]=(.ids[$opener]+1) | .steps[$opener].words[22]=.ids[$opener] |
    .steps[$release].third_release_action |= (.home_opening.token+=1 | .emitted.token+=1 | .selected.token+=1) |
    .receipt.release=.steps[$release].third_release_action |
    .steps[$release].words[22]+=1 | .ids[$release]+=1);
def counterfeit_refused($lane;$m;$prompt;$loci;$target;$at):
  mutate_home_preamble($lane;$m.release;$prompt) as $counterfeit |
  try (third($counterfeit;$prompt;$loci;$m.repeated_opening;$m.third_job;$target;$at;"home") | false) catch true;

$reference[0] as $ref |
$signed[0] as $old |
($old|words) as $old_words |
($old.turns[0].prompt_ids+$old.turns[0].reply_ids|length) as $base |
$old.turns[1].prompt_ids as $prompt |
loci($ref;$prompt;$base;"spent") as $sites |
[inputs | . as $record |
  (input_filename|split("/")[-1]|rtrimstr(".trace.json")|split("-")) as [$entry,$third] |
  $record.turns[1].question_reader_trace as $trace |
  require(($record.turns[0]|del(.question_reader_trace))==($old.turns[0]|del(.question_reader_trace)) and
    $record.turns[1].prompt_ids==$prompt and
    ($entry=="original" and $action=="repeat" or ($record|words)==$old_words);
    "spent history/no-op corrupted") |
  {entry:$entry,third:$third,attempts:[ ["first","retry"][] as $phase |
    capture($trace;$phase) as $lane | select($lane!=null) |
    measurements($ref;$lane;$prompt;$sites;$entry;$third) as $m |
    require(if $action=="stop" then $m.entry==null and $m.release==null
      elif $entry=="native" then $m.entry.decision=="native" and $m.release==null
      elif $entry=="rival" then $m.entry.same_id_home_refused and $m.release==null
      else $m.entry.decision=="selected" and $m.third_job.cursor_complete==true and
        ($third=="native" and $m.release.decision=="native" or
         $third=="stop" and $m.release.action=="stop" and $m.stop=="eos" or
         $third=="home" and $m.release.action=="home" and $m.release.authentic_home==true and
           $m.release.home_opener_matches_target==true and
           counterfeit_refused($lane;$m;$prompt;$sites;$ref.expected;$ref.decision_offset))
      end; "spent action did not exercise assigned physical opportunity") |
    {attempt:$phase,entry:$m.entry.decision,release:$m.release.decision,action:$m.release.action,
     candidate:$m.entry.candidate,attached:$m.entry.actual,home:$m.release.home_opening,
     earlier:$m.release.home_opening_earlier,stop:$m.stop,steps:$m.steps} ]} ] |
require(length==9 and (map([.entry,.third])|unique|length)==9; "spent panel omitted an arm")
