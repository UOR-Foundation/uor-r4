include "physical";
include "addresses";

include "successor";

def validate_reference($w;$b;$s;$f;$p;$rv;$old;$next;$metadata):
  reference($b;$s;$f;$p) |
  opener_reference($w;$rv;$old) |
  successor_reference($w;$old;$next) as $r |
  if $w.reached then
    need(($b|keys)==["id","prompt"] and ($s|keys)==["home","id","job"] and
      ($f|keys)==["id","pending"] and ($p|keys)==["id","pending"] and
      ($w.expected|length)<=48 and $w.first_stop=="eos" and $w.first_reply[-1]==1 and
      ($w.first_prompt+$w.first_reply)==$w.prompt[:(($w.first_prompt|length)+($w.first_reply|length))] and
      $w.sources.job.turn==2 and $w.sources.home.turn==2 and
      all([$w.sources.job,$w.sources.home][]; .start >= $w.user_ranges[1][0] and .period < $w.user_ranges[1][1]) and
      $old.decoy_opener_index >= $w.user_ranges[1][0] and $old.decoy_successor_index < $w.user_ranges[1][1] and
      $metadata=={id:$w.id,pair:$w.pair,rival_your_index:$r.rival_your,rival_job_index:$r.rival_job,
        rival_next_index:$r.rival_after_job,rival_next_token_id:$r.rival_after_token,
        assistant_your_index:$r.assistant_your,assistant_job_index:$r.assistant_job,
        assistant_next_index:$r.assistant_after_job,assistant_next_token_id:435,
        first_prompt_length:($w.first_prompt|length),first_reply_length:($w.first_reply|length),
        second_prompt_length:($w.prompt|length),second_user:$w.user_ranges[1],job:$s.job,home:$s.home,
        reference_length:($w.expected|length)};
      "independent successor metadata, stock history or strict blind inputs disagree "+$w.id) |
    $r
  else
    need($metadata==null;"unreached row has successor metadata "+$w.id) | null
  end;

def check_pairs:
  need(all(.rows|group_by(.pair)[]; sort_by(.pending) as [$three,$two] |
    length==2 and $two.pending=="stop" and $three.pending=="job" and
    ($two|{conditions,context,question,common_instruction,first_prompt,first_reply,first_stop,decoy})==
    ($three|{conditions,context,question,common_instruction,first_prompt,first_reply,first_stop,decoy}) and
    $two.instruction!=$three.instruction and
    (if $two.reached and $three.reached then
       $two.sources==$three.sources and
       $two.expected[:-1]==$three.expected[:$three.home_period+1] and
       $two.copy[:-1]==$three.copy[:$three.home_period+1] and $two.prompt!=$three.prompt
     else true end));
    "pair facts, history, gold prefix or planned directions disagree");

def index_references:
  (.rows|map(.id)) as $ids |
  ([.rows[]|select(.reached)|.id]) as $ready |
  need(($ids|length)>0 and ($ids|length)==($ids|unique|length);"empty or duplicate planned rows") |
  check_pairs |
  reduce [[$blind[0],"blind"],[$spans[0],"spans"],[$first[0],"first-home"],[$pending[0],"pending"],
          [$rival[0],"rival"],[$opener[0],"opener-reference"],[$next[0],"successor-rival"],[$meta[0],"successor-reference"]][] as [$p,$tag]
    (.; packet($p;$ready;$tag)) |
  ([$blind,$spans,$first,$pending,$rival,$opener,$next,$meta]|map(.[0].rows|INDEX(.id))) as [$b,$s,$f,$p,$rv,$o,$n,$m] |
  .rows as $rows |
  [ $rows[] | . as $w | .id as $id |
    validate_reference($w;$b[$id];$s[$id];$f[$id];$p[$id];$rv[$id];$o[$id];$n[$id];$m[$id]) as $r |
    {reference:$w,opener:$o[$id],successor:$r} ] |
  need(all(group_by(.reference.pair)[]; sort_by(.reference.pending) as [$three,$two] |
    if $two.reference.reached and $three.reference.reached then
      ($two.successor.rival_after_job+1) as $end |
      ($two.opener|{decoy_opener_index,decoy_successor_index,decoy_successor_token_id})==
      ($three.opener|{decoy_opener_index,decoy_successor_index,decoy_successor_token_id}) and
      ($two.successor|{rival_your,rival_job,rival_after_job,rival_after_token})==
      ($three.successor|{rival_your,rival_job,rival_after_job,rival_after_token}) and
      $two.reference.prompt[:$end]==$three.reference.prompt[:$end]
    else true end);
    "paired controls do not share the two physical user addresses");
