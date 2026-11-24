include "physical";
include "addresses";
include "successor";
include "value";

def job_frame: [2997,1541,435];
def home_frame: [617,2097,315];

def original_region($w;$role;$frame;$at):
  $w.sources[$role] as $span |
  [$span.start,$span.period] as [$start,$end] |
  need(($start|id_ok) and ($end|id_ok) and $start<$end and
       $span.turn==2 and $start >= $w.user_ranges[1][0] and $end < $w.user_ranges[1][1] and
       $end < ($w.prompt|length) and $w.prompt[$end]==16 and
       $span.punctuation=="." and $span.punctuation_token==16 and
       $span.ids==$w.prompt[$start:$end] and all($span.ids[];id_ok and .!=0 and .!=1 and .!=16 and .!=201);
       "invalid original "+$role+" span "+$w.id) |
  {role:$role, start:$at, value_start:($at+($frame|length)),
   period:($at+($frame|length)+$end-$start), first_source:$start, last_source:$end,
   tokens:($frame+$w.prompt[$start:$end+1]),
   sources:([$frame[]|null]+[range($start;$end+1)])};

def reconstructed($w):
  original_region($w;"job";job_frame;0) as $job |
  original_region($w;"home";home_frame;$job.period+1) as $home |
  original_region($w;"job";job_frame;$home.period+1) as $third |
  (if $w.release_action=="home" then original_region($w;"home";home_frame;$third.period+1) else null end) as $fourth |
  ([$job,$home,$third,$fourth]|map(select(.!=null))) as $regions |
  {job:$job,home:$home,third:$third,fourth:$fourth,
   expected:([$regions[].tokens[]]+[1]),copy:([$regions[].sources[]]+[null])};

def read_references:
  (.rows|map(.id)) as $ids |
  ([.rows[]|select(.reached)|.id]) as $ready |
  need(($ids|length)>0 and ($ids|length)==($ids|unique|length) and
    all(.rows[]; (.id|type)=="string" and (.pair|type)=="string" and
         (.reached|type)=="boolean" and (.release_action=="stop" or .release_action=="home") and
         .pending=="job" and .item_count==(if .release_action=="stop" then 3 else 4 end));
       "duplicate or invalid issued rows/directions") |
  need(all((.rows|group_by(.pair))[]; sort_by(.release_action) as [$h,$s] |
    length==2 and $h.release_action=="home" and $s.release_action=="stop" and
    ($h|{conditions,context,question,common_instruction,first_prompt,first_reply,first_stop,decoy})==
    ($s|{conditions,context,question,common_instruction,first_prompt,first_reply,first_stop,decoy}) and
    $h.instruction!=$s.instruction and
    (if $h.reached and $s.reached then $h.prompt!=$s.prompt and
       ($h.sources|{job,home,third})==($s.sources|{job,home,third}) and
       $h.expected[:$h.third_period+1]==$s.expected[:-1] and
       $h.copy[:$h.third_period+1]==$s.copy[:-1] else true end));
       "pair history, facts, wording or requested directions disagree") |
  reduce [[$blind[0],"blind"],[$spans[0],"spans"],[$first[0],"first-home"],
          [$pending[0],"pending"],[$rival[0],"rival"],[$opener[0],"opener-reference"],
          [$next[0],"successor-rival"]][] as [$p,$name] (.;packet($p;$ready;$name)) |
  ([$blind,$spans,$first,$pending,$rival,$opener,$next] |
    map(.[0].rows|INDEX(.id))) as [$b,$s,$f,$p,$r,$o,$n] |
  [.rows[] | . as $w | .id as $id |
    if $w.reached then
      reconstructed($w) as $g |
      need($g.expected==$w.expected and $g.expected==$w.expected_full and
           $g.copy==$w.copy and $g.copy==$w.expected_full_sources and
           ($g.expected|length)<=48 and
           [$g.job.period,$g.home.period,$g.third.period,$g.fourth.period]==
             [$w.first_period,$w.home_period,$w.third_period,$w.fourth_period] and
           $w.sources.third==$w.sources.job and
           $w.sources.fourth==(if $w.release_action=="home" then $w.sources.home else null end) and
           ($s[$id]|keys)==["home","id","job"] and $s[$id].job==endpoint($w;"job") and
           $s[$id].home==endpoint($w;"home") and
           ($s[$id].job[1] < $s[$id].home[0] or $s[$id].home[1] < $s[$id].job[0]) and
           $b[$id]=={id:$id,prompt:$w.prompt} and
           $f[$id]=={id:$id,pending:"home"} and $p[$id]=={id:$id,pending:"job"} and
           $w.first_stop=="eos" and $w.first_reply[-1]==1 and
           ($w.first_prompt+$w.first_reply)==$w.prompt[:(($w.first_prompt|length)+($w.first_reply|length))];
           "frozen labels/sidecars do not reconstruct from physical prompt "+$id) |
      verify_value_reference($w) |
      opener_reference($w;$r[$id];$o[$id]) |
      successor_reference($w;$o[$id];$n[$id]) as $next_ref |
      {reference:$w,original:$g,opener:$o[$id],successor:$next_ref}
    else {reference:$w} end];
