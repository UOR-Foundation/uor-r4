def require($ok;$why): if $ok then . else error($why) end;
def first_eos: .[-1]==1 and all(.[:-1][];.!=1);
($refs[0]|INDEX(.id)) as $g |
($bounds[0]|INDEX(.id)) as $b |
($spans[0]|INDEX(.id)) as $s |
($diffs[0]|INDEX(.pair_id)) as $d |
($stock[0]|INDEX(.id)) as $t |
require((keys==["home_form","job_form","rows"]) and (.rows|length==$expected) and ([$g,$b,$s,$t]|all(length==$expected));"packet census") |
[.rows[] as $r | $g[$r.id] as $ref | $b[$r.id] as $q | $s[$r.id] as $span |
  $t[$r.id].turns as $turns | $t[$r.id].artifact_sha256 as $artifact |
  $d[$ref.pair][$ref.intent] as $diff | $diff.prompt_token_range as $range |
  require(($r|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    ($r.role=="job") and ($r.id|test("^[a-f0-9]{64}$")) and
    ($q.question_text|ltrimstr(" "))==$ref.question and
    ($diff.id==$r.id) and ($r.prompt[$range[0]:$range[1]]==$diff.token_ids) and
    ($r.prompt[$q.question_start:$q.question_end]==$q.question_token_ids) and
    (($r.ordinary_reply|(first_eos or (length==48 and all(.[];.!=1))))) and
    ($r.job_entry_start==$span.job_start) and ($r.home_entry_start==$span.home_start) and
    ($r.prompt[$span.job_start:($span.job_period+1)]==$span.job_tokens) and
    ($r.prompt[$span.home_start:($span.home_period+1)]==$span.home_tokens) and
    ($r.prompt[$span.terminal_address]==$span.terminal_token) and
    ($ref.gold|first_eos) and
    ($ref.intent=="stop" or $ref.intent=="continue") and
    ($ref.gold == ($ref.prefix + (if $ref.intent=="stop" then [1] else $ref.home+[1] end))) and
    ($ref.home[0]!=1) and
    ($ref.ending=="now" or $ref.ending=="present");"row provenance " + $r.id) |
  {id:$r.id,second_stop:$turns[1].stop,pair:$ref.pair,ending:$ref.ending,intent:$ref.intent,wording:$ref.wording,assignment:$ref.assignment,
   value_pair:$ref.value_pair,prefix:$ref.prefix,question:$diff.token_ids,
   history:$r.prompt[:$range[0]],suffix:$r.prompt[$range[1]:],entry:[$r.job_entry_start,$r.home_entry_start]}] |
require((map(.id)|unique|length)==$expected;"row uniqueness") |
group_by(.pair) |
require(length==($expected/2) and all(.[];
  length==2 and (map(.intent)|sort)==["continue","stop"] and
  (map(.question)|unique|length)==2 and
  (map({ending,wording,assignment,value_pair,prefix,history,suffix,entry})|unique|length)==1
);"paired capture") |
require((map(.[0]|[.ending,.wording,.assignment,.value_pair])|unique|length)==($expected/2) and
 (map(.[0].ending)|unique|length)==2 and (map(.[0].wording)|unique|length)==($expected/64) and
 (map(.[0].assignment)|unique|length)==2 and (map(.[0].value_pair)|unique|length)==8;
 "crossing census") |
{rows:(map(length)|add),pairs:length,second_stop_counts:([.[][]|.second_stop]|group_by(.)|map({stop:.[0],rows:length})),strata:(map(.[0]|[.ending,.wording,.assignment,.value_pair])|unique|length)}
