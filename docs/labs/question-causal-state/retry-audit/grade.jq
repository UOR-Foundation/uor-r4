include "common";

def names: ["baseline","correct","swapped"];
def arm($intent;$name):
  if $name=="baseline" then "baseline"
  elif ($name=="correct")==($intent=="stop") then "nothing"
  else "home" end;
def score_retry($row;$reply):
  $row.gold as $gold | $row.boundary as $k |
  first_difference($reply;$gold) as $first |
  ($reply[:$k]==$gold[:$k]) as $through |
  {reply:$reply,first:$first,expected:(if $first==null then null else $gold[$first] end),
   actual:(if $first==null then null else $reply[$first] end),
   phase:(if $first==null then "exact"
          elif $first<$k then "first_sentence"
          elif $first==$k then "after_period" else "later_in_reply" end),
   through_period:$through,boundary_actual:$reply[$k],
   boundary_correct:($through and $reply[$k]==$gold[$k]),
   through_text:($reply[:($gold|length)-1]==$gold[:-1]),ended_eos:($reply[-1]==1),
   exact:($first==null)};
def clean_grade: del(.text,.expected_piece,.actual_piece);
def capture_prefix($r;$m;$dispatch;$record):
  $record.transcript as $t |
  $t.turns[0] as $lead | $t.turns[1] as $ask |
  ($lead.prompt_ids+$lead.reply_ids) as $context |
  require($t.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
          $t.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
          $t.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
          $lead.user==$m.turns[0] and ($t.turns|length)==(if $r.reached then 2 else 1 end)
          and (if $r.reached then
            $lead.stop=="eos" and valid_gold($lead.reply_ids) and $ask.user==$m.turns[1]
            and $ask.prompt_ids[:($context|length)]==$context and $ask.prompt_ids==$dispatch.prompt
            and $ask.reply_ids==$dispatch.ordinary_reply
            and $dispatch.prompt[$dispatch.job_entry_start:
                $dispatch.job_entry_start+$r.boundary-3]==$r.gold[3:$r.boundary]
          else $lead.stop!="eos" end);
          "invalid captured history or copied span \($r.id)");
def validate_reference($r;$m):
  $r.gold as $gold | $r.boundary as $k |
  require($r.id==$m.id and $r.pair_id==$m.pair_id and $r.wording==$m.wording and
          $r.intent==$m.intent and $r.job==$m.job_value and $r.home==$m.home_value and
          $m.role=="job" and $m.cohort=="fresh_job_home" and ($r.reached|type)=="boolean" and
          ($r.intent|IN("stop","continue")) and $r.answer==$m.answer and
          $m.first_sentence==(" Your job is "+$r.job+".") and
          $r.answer==($m.first_sentence+(if $r.intent=="continue" then " You live in "+$r.home+"." else "" end))
          and valid_gold($gold) and ($k|is_u32) and $k>3 and $k<($gold|length)
          and $gold[$k-1]==16 and $r.boundary_expected==$gold[$k] and
          (if $r.intent=="stop" then $k==($gold|length)-1 and $gold[$k]==1
           else $k<($gold|length)-2 and $gold[$k]==617 and $gold[-2]==16 end);
          "invalid sealed reference \($r.id)");
def row($b;$s;$m;$a;$record;$dispatch):
  validate_reference($b;$m) |
  capture_prefix($b;$m;$dispatch;$record) |
  require($s==null or ($b|del(.baseline,.correct,.swapped))==($s|del(.baseline,.correct,.swapped));
     "grade references changed between policies \($b.id)") |
  if $b.reached then
    require($a!=null and $dispatch!=null and
          $b.correct_state==arm($b.intent;"correct") and $b.swapped_state==arm($b.intent;"swapped");
          "reach or state mapping disagrees \($b.id)") |
    ({id:$b.id,pair_id:$b.pair_id,wording:$b.wording,intent:$b.intent,
      reached:true,gold:$b.gold,boundary:$b.boundary} +
      reduce names[] as $name ({};
        $a.arms[arm($b.intent;$name)] as $raw |
        score_retry($b;$raw.blanket_reply) as $blanket |
        (if $s==null then null else score_retry($b;$raw.selective_reply) end) as $selective |
        score_retry($b;$raw.earlier_reply) as $first |
        require($blanket==($b[$name]|clean_grade) and
               ($s==null or $selective==($s[$name]|clean_grade));
               "independent numeric grade differs \($b.id)/\($name)") |
        .[$name]={blanket:$blanket,selective:$selective,first_pass:$first,
                  missed:$raw.missed,unresolved:$raw.unresolved,
                  blanket_retry:$raw.blanket_retry,selective_retry:$raw.selective_retry,
                  earliest_token_delta:(if $s==null then null
                    else first_difference($raw.blanket_reply;$raw.selective_reply) end)}))
  else
    require($a==null and $dispatch==null and all(names[]; $b[.]==null and $s[.]==null);
          "unreached case has a prediction \($b.id)") |
    {id:$b.id,pair_id:$b.pair_id,wording:$b.wording,intent:$b.intent,reached:false}
  end;
def aggregate($rows;$name):
  [$rows[].[$name]] |
  {first_pass_exact:([.[]|select(.first_pass.exact)]|length),
   first_pass_exact_discarded:([.[]|select(.first_pass.exact and .blanket_retry)]|length),
   first_pass_exact_discarded_ids:([$rows[]|select(.[$name].first_pass.exact and .[$name].blanket_retry)|.id]),
   blanket_exact:([.[]|select(.blanket.exact)]|length),
   selective_exact:([.[]|select(.selective.exact)]|length),
   blanket_retried:([.[]|select(.blanket_retry)]|length),
   selective_retried:([.[]|select(.selective_retry)]|length),
   improved:([.[]|select(.selective!=null and (.blanket.exact|not) and .selective.exact)]|length),
   regressed:([.[]|select(.selective!=null and .blanket.exact and (.selective.exact|not))]|length),
   blanket_first_error_by_phase:([.[].blanket.phase]|group_by(.)|map({phase:.[0],rows:length})),
   selective_first_error_by_phase:([.[].selective.phase|select(.!=null)]|group_by(.)|map({phase:.[0],rows:length}))};

only_document("blanket grades";$blanket).rows as $b |
(if ($selective|length)>0 then only_document("selective grades";$selective).rows else null end) as $s |
only_document("audit";$audit).rows as $a |
only_document("dispatch";$dispatch).rows as $d |
only_document("manifest";$manifest) as $m |
([$b[].id]|sort) as $ids |
([$b[]|select(.reached)|.id]|sort) as $reached |
require(($ids|length)==128 and $ids==($ids|unique) and $ids==([$m[].id]|sort) and
     $ids==([$records[].id]|sort) and ($s==null or $ids==([$s[].id]|sort)) and
     $reached==([$a[].id]|sort) and $reached==([$d[].id]|sort) and
     ([$m[].turns]|unique|length)==128 and
     ([$m[]|[.wording,.intent]]|group_by(.)|map(length))==[16,16,16,16,16,16,16,16];
     "graded cohort or dispatch is incomplete") |
(INDEX($m[];.id)) as $m | (INDEX($s[]?;.id)) as $s |
(INDEX($a[];.id)) as $a | (INDEX($d[];.id)) as $d |
(INDEX($records[] | .transcript |= fromjson;.id)) as $c |
[$b[] as $r | row($r;$s[$r.id];$m[$r.id];$a[$r.id];$c[$r.id];$d[$r.id])] as $rows |
($rows|group_by(.pair_id)) as $pairs |
require(($pairs|length)==64 and all($pairs[]; length==2 and
    (map(.intent)|sort)==["continue","stop"] and .[0].wording==.[1].wording and
    .[0].reached==.[1].reached and .[0].boundary==.[1].boundary and
    .[0].gold[:.[0].boundary]==.[1].gold[:.[1].boundary] and
    $m[.[0].id].job_value==$m[.[1].id].job_value and
    $m[.[0].id].home_value==$m[.[1].id].home_value and
    $c[.[0].id].transcript.turns[0]==$c[.[1].id].transcript.turns[0]);
    "invalid matched pairs") |
{attempted:($ids|length),reached:($reached|length),pairs:($pairs|length),
 reached_pairs:([$pairs[]|select(.[0].reached)]|length),
 classes:(reduce ("stop","continue") as $intent ({};
    [$rows[]|select(.intent==$intent and .reached)] as $r |
    .[$intent]=(reduce names[] as $name ({}; .[$name]=aggregate($r;$name))))),
 paired_exact:(reduce names[] as $name ({}; .[$name]=
   {blanket:([$pairs[]|select(all(.[];.[$name].blanket.exact))]|length),
    selective:([$pairs[]|select(all(.[];.[$name].selective.exact))]|length)})),
 rows:$rows}
