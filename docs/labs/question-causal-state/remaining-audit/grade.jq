include "common";

def named_arms: ["baseline","correct","swapped"];
def raw_arms: ["baseline","nothing","home"];
def mappings($intent):
  if $intent=="stop" then {baseline:"baseline",correct:"nothing",swapped:"home"}
  else {baseline:"baseline",correct:"home",swapped:"nothing"} end;
def grade($row;$reply):
  $row.gold as $gold | $row.boundary as $boundary |
  first_difference($reply;$gold) as $first |
  ($reply[:$boundary]==$gold[:$boundary]) as $through |
  {reply:$reply,first:$first,exact:($first==null),
   phase:(if $first==null then "exact"
          elif $first<$boundary then "first_sentence"
          elif $first==$boundary then "after_period"
          else "later_in_reply" end),
   expected:(if $first==null then null else $gold[$first] end),
   actual:(if $first==null then null else $reply[$first] end),
   through_period:$through,boundary_actual:$reply[$boundary],
   boundary_correct:($through and $reply[$boundary]==$gold[$boundary]),
   through_text:($reply[:($gold|length)-1]==$gold[:-1]),ended_eos:($reply[-1]==1)};
def verify_reference($r;$m):
  $r.boundary as $k | $r.gold as $gold |
  require($r.id==$m.id and $r.pair_id==$m.pair_id and $r.intent==$m.intent and
     $r.wording==$m.wording and $r.job==$m.job_value and $r.home==$m.home_value and
     $m.value==$m.job_value and $m.role=="job" and $m.cohort=="fresh_job_home" and
     ($r.intent|IN("stop","continue")) and ($r.reached|type)=="boolean" and
     ($m.turns|length)==2 and
     $m.first_sentence==(" Your job is "+$r.job+".") and
     $r.answer==$m.answer and $r.answer==($m.first_sentence +
        (if $r.intent=="continue" then " You live in "+$r.home+"." else "" end)) and
     valid_gold($gold) and ($k|is_u32) and $k>0 and $k<($gold|length) and
     $gold[$k-1]==16 and $r.boundary_expected==$gold[$k] and ($r.wording|IN("w0","w1","w2","w3")) and
     (if $r.intent=="stop" then $k==($gold|length)-1 and $gold[$k]==1
      else $k<($gold|length)-2 and $gold[$k]==617 and $gold[-2]==16 end);
     "reference or manifest mismatch \($r.id)");
def released($pass):
  if $pass.lookup==null then null else
    {outcome:$pass.lookup.outcome,form:$pass.lookup.winner.form,
     home_already_present:$pass.lookup.home_already_present,
     token:$pass.emission.emitted,source:$pass.emission.source,
     proposal_raw:$pass.emission.proposal_raw} end;
def compare_states($audit):
  $audit.arms.nothing[-1] as $nothing |
  $audit.arms.home[-1] as $home |
  {both_released:($nothing.lookup!=null and $home.lookup!=null),
   tier_changed:($nothing.lookup.outcome!=$home.lookup.outcome),
   form_changed:($nothing.lookup.winner.form!=$home.lookup.winner.form),
   proposal_changed:($nothing.emission.proposal_raw!=$home.emission.proposal_raw),
   token_changed:($nothing.emission.emitted!=$home.emission.emitted),
   source_changed:($nothing.emission.source!=$home.emission.source)};
def compare_capture($r;$m;$record;$d):
  $record.transcript as $t | $t.turns[0] as $first | $t.turns[1] as $second |
  ($first.prompt_ids+$first.reply_ids) as $history |
  require($record.id==$r.id and $t.artifact_sha256==
      "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
      $t.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
      ($t.turns|length)==(if $r.reached then 2 else 1 end) and
      $first.user==$m.turns[0] and
      (if $r.reached then
        $first.stop=="eos" and valid_gold($first.reply_ids) and
        $second.user==$m.turns[1] and $second.prompt_ids==$d.prompt and
        $second.reply_ids==$d.ordinary_reply and
        $second.prompt_ids[:($history|length)]==$history and
        ($d.prompt[$d.job_entry_start:$d.job_entry_start+$r.boundary-3]==$r.gold[3:$r.boundary])
       else $first.stop!="eos" end);
      "frozen capture history or entry differs \($r.id)");
def check_row($r;$m;$record;$p;$a;$d):
  verify_reference($r;$m) | compare_capture($r;$m;$record;$d) |
  if $r.reached then
    require($p!=null and $a!=null and $d!=null and $p.prompt==$d.prompt;
       "reached row missing raw input, prediction or audit \($r.id)") |
    mappings($r.intent) as $mapping |
    require($r.correct_state==$mapping.correct and $r.swapped_state==$mapping.swapped;
        "incorrect correct/swap mapping \($r.id)") |
    reduce named_arms[] as $arm ($r;
      $mapping[$arm] as $name |
      grade($r;$p[$name].reply) as $independent |
      require($independent==($r[$arm]|del(.text,.expected_piece,.actual_piece));
         "numeric grade mismatch \($r.id)/\($arm)") |
      .[$arm] += {release:released($a.arms[$name][-1]),terminal:$a.arms[$name][-1].terminal}) |
    .state_changes=compare_states($a) |
    .early_difference=first_difference($p.nothing.reply;$p.home.reply) |
    .paired_current_decision=[raw_arms[] | . as $arm | released($a.arms[$arm][-1])] |
    require((.state_changes.both_released or .early_difference==null) and
       (if .state_changes.both_released and .early_difference!=null then
           .early_difference >= $a.arms.nothing[-1].lookup.index
        else true end); "changed output before intervention \($r.id)")
  else
    require($p==null and $a==null and $d==null and
       all(named_arms[]; $r[.]==null); "unreached row has model evidence \($r.id)") |
    $r
  end;

def metric($rows;$arm):
  [$rows[] | .[$arm]] |
  {through_period:([.[]|select(.through_period)]|length),
   early_errors:([.[]|select(.phase=="first_sentence")]|length),
   boundary_errors:([.[]|select(.phase=="after_period")]|length),
   later_errors:([.[]|select(.phase=="later_in_reply")]|length),
   boundary_correct:([.[]|select(.boundary_correct)]|length),
   through_text:([.[]|select(.through_text)]|length),
   exact:([.[]|select(.exact)]|length),
   released:([.[]|select(.release!=null)]|length),
   terminal_eos:([.[]|select(.ended_eos)]|length),
   outcomes:([.[].release.outcome // "unreached_decision"]|group_by(.)|map({key:.[0],value:length})|from_entries),
   native_form_eos:([.[]|select(.release.outcome=="form" and .release.token==1)]|length),
   native_form_home:([.[]|select(.release.outcome=="form" and .release.form==1553)]|length),
   ladder_eos:([.[]|select(.release.outcome=="ladder" and .release.token==1)]|length)};
def validate_pair($p):
  ($p|length)==2 and ($p|map(.intent)|sort)==["continue","stop"] and
  $p[0].job==$p[1].job and $p[0].home==$p[1].home and $p[0].wording==$p[1].wording and
  $p[0].reached==$p[1].reached and $p[0].boundary==$p[1].boundary and
  $p[0].gold[:$p[0].boundary]==$p[1].gold[:$p[1].boundary];
def pair_decisions($p):
  [range(0;raw_arms|length) as $i |
    $p[0].paired_current_decision[$i] as $a | $p[1].paired_current_decision[$i] as $b |
    {arm:raw_arms[$i],both:($a!=null and $b!=null),
     same:($a!=null and $b!=null and $a==$b),stop:$a,continue:$b}];

only_document("grades";$grades).rows as $g |
only_document("manifest";$manifest) as $m |
only_document("audit";$audit).rows as $a |
only_document("predictions";$predictions) as $p |
only_document("dispatch";$dispatch).rows as $d |
([$g[].id]|sort) as $all_ids |
([$g[]|select(.reached)|.id]|sort) as $reached |
require($all_ids==([$m[].id]|sort) and $all_ids==($all_ids|unique) and ($all_ids|length)==128
   and $all_ids==([$records[].id]|sort) and $reached==([$a[].id]|sort) and $reached==([$p[].id]|sort) and $reached==([$d[].id]|sort);
   "grade, manifest and reached identities differ") |
(INDEX($m[];.id)) as $by_manifest | (INDEX($p[];.id)) as $p |
(INDEX($a[];.id)) as $a | (INDEX($d[];.id)) as $d | (INDEX($records[] | .transcript |= fromjson;.id)) as $c |
[$g[] as $r | check_row($r;$by_manifest[$r.id];$c[$r.id];$p[$r.id];$a[$r.id];$d[$r.id])] as $rows |
($rows|group_by(.pair_id)) as $pairs |
require(($pairs|length)==64 and all($pairs[]; validate_pair(.) and
    $c[.[0].id].transcript.turns[0]==$c[.[1].id].transcript.turns[0]) and
    ([$m[] | .turns] | unique | length)==128 and
    ([$m[] | [.wording,.intent]] | group_by(.) | map(length))==[16,16,16,16,16,16,16,16];
    "invalid pair, wording or history coverage") |
{attempted:($rows|length),reached:($reached|length),pairs:($pairs|length),
 reached_pairs:([$pairs[]|select(.[0].reached)]|length),
 pair_exact:(reduce named_arms[] as $arm ({}; .[$arm]=
     ([$pairs[]|select(all(.[];.[$arm].exact))]|length))),
 state_changes:(reduce ("both_released","tier_changed","form_changed","proposal_changed",
     "token_changed","source_changed") as $key ({}; .[$key]=
       ([$rows[]|select(.state_changes[$key])]|length))),
 classes:(reduce ("stop","continue") as $intent ({}; [$rows[]|select(.intent==$intent)] as $c |
    [$c[]|select(.reached)] as $r |
    .[$intent]={attempted:($c|length),reached:($r|length),
      arms:(reduce named_arms[] as $arm ({};.[$arm]=metric($r;$arm)))})),
 pair_decisions:[$pairs[]|select(.[0].reached)|{pair_id:.[0].pair_id,arms:pair_decisions(.)}],
 rows:$rows}
