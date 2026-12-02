include "raw";
include "events";

def paths_to_id: split("/")[-2:] | .[1] |= rtrimstr(".json");
def key: input_filename|paths_to_id;
def second_source($arm):
  ($arm|split("-")[0]) as $p | {native:"native",job:"original",home:"rival"}[$p];
def later_action($arm; $target):
  ($arm|split("-")[1]) as $p |
  if $p=="native" then "native" elif $p=="correct" then $target
  elif $p=="swapped" then (if $target=="home" then "stop" else "home" end) else null end;
def main($row; $group; $arm):
  . as $run | .turns as $turns |
  $turns[0] as $first | $turns[1] as $second |
  require($run.schema=="uor-r4.uor-chat-discrete-script/1" and
    $run.protocol=="uor-r4.literal-role-dialogue/2" and $run.requested_turns==2 and
    1<=($turns|length) and ($turns|length)<=2 and
    [$turns[].user]==$row.turns[:($turns|length)] and
    ($row.first_prompt==null or $first.prompt_ids==$row.first_prompt) and
    (if $first.stop=="eos" then $second!=null else $second==null end) and
    $run.completed_turns==([$turns[]|select(.stop=="eos")]|length) and
    ($row.expected|type)=="array" and $row.expected[-1]==1 and ($row.expected[:-1]|index(1))==null;
    "invalid transcript or expected EOS") |
  ($first.prompt_ids+$first.reply_ids) as $history | ($history|length) as $base |
  require($second==null or ($second.prompt_ids[:$base]==$history and
    ($row.second_suffix==null or $second.prompt_ids[$base:]==$row.second_suffix));
    "turn two did not use the generated first assistant history and frozen user suffix") |
  [$turns[] as $turn |
    capture($turn.question_reader_trace;"first") as $initial |
    capture($turn.question_reader_trace;"retry") as $retry |
    require(($retry//$initial).ids==$turn.reply_ids and public_stop(($retry//$initial).stop)==$turn.stop;
      "returned turn and actual traced attempt disagree") |
    {first:$initial,retry:$retry}] as $lanes |
  (if $second==null then null else loci($row;$second.prompt_ids;$base;$group) end) as $loci |
  second_source($arm) as $source_policy | later_action($arm;($row.completion//"stop")) as $release_policy |
  (if $group=="fresh" then "repeat" else "stop" end) as $second_action |
  require(if $source_policy!=null then all($turns[];
    .question_reader_trace.selection=={repeated_value:{action:$second_action, entry:$source_policy, release:$release_policy}})
    elif $arm=="baseline" then all($turns[];
      .question_reader_trace.selection=={address_comparison:{action:$second_action,first_job:"question",successor:"generated"}})
    elif $arm=="stock" then all($turns[]; .question_reader_trace.selection=="verified_entry_and_opening")
    else true end; "raw process used the wrong intervention policy") |
  require($source_policy==null or ($second==null or $second.question_reader_trace.repeat_value_attempts!=null);
    "candidate omitted the per-attempt stop and intervention receipt") |
  {id:$row.id,cohort:$group,arm:$arm,pair:$row.pair,completion:($row.completion//"stop"),
   order:$row.order,wording:$row.wording,fact:$row.fact,loci:$loci,target:$row.expected,
   identity:[$run.artifact_sha256,$run.question_reader_sha256,$run.tokenizer_sha256],
   earlier:{prompt:$first.prompt_ids,ids:$first.reply_ids,stop:$first.stop,
     first_words:[$lanes[0].first.steps[].words],retry_words:(if $lanes[0].retry==null then null
       else [$lanes[0].retry.steps[].words] end)},
   prompt:$second.prompt_ids,reached:($second!=null),
   first:measurements($row;$lanes[1].first;$second.prompt_ids;$loci;$source_policy;$release_policy),
   retry:measurements($row;$lanes[1].retry;$second.prompt_ids;$loci;$source_policy;$release_policy),
   returned:(if $second==null then null elif $lanes[1].retry==null then "first" else "retry" end)};

INDEX($references[0][];.id) as $registry |
reduce inputs as $doc ({};
  key as [$view,$id] |
  require(([$view]|inside(["plain","trace","replay"])) and $registry[$id]!=null and .[$id][$view]==null;
    "unknown or duplicate process/ID: " + $view + "/" + $id) |
  .[$id][$view]=$doc) |
require(length==($registry|length); "missing process IDs") |
to_entries[] | .key as $id | .value as $set |
try (
  $set | views($set;$id) as $trace |
  $trace | main($registry[$id];$group;$arm) + {signed_match:$signed_checked}
) catch error($group + "/" + $arm + "/" + $id + ": " + .)
