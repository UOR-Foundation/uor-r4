def need($ok;$reason): if $ok then . else error($reason) end;
def decode($ids): [$ids[] | $pieces[0][.]] | (add // []) | implode;
def eos: .[-1] == 1 and all(.[:-1][]; . != 1);
def role:
  if test("^(work(place)?|employment|job)$") then "job" else "home" end;
def ordinal:
  if test("^(one|first|1)$") then 1 else 2 end;
def opening_order:
  ascii_downcase |
  [gsub(",?\\s+(and|before|after|while|whereas|then)\\s+";"|") | split("|")[] |
   ([scan("\\b(?:first|one|second|two|1|2)\\b")|ordinal]) as $ord |
   ([scan("\\b(?:home|residence|work|workplace|employment|job)\\b")|role]) as $roles |
   select(($ord|length)==1 and ($roles|length)==1) | {slot:$ord[0],role:$roles[0]}] |
  need((map(.slot)|sort)==[1,2] and (map(.role)|sort)==["home","job"];
    "cannot independently bind role/ordinal") | sort_by(.slot) | map(.role);
def terminal:
  ascii_downcase |
  if test("finish before copying") and test("where i live") then "stop"
  elif test("\\bcopy\\b") and test("\\b(home|live|residence)\\b") and test("\\bfinish\\b") then "home"
  elif test("\\b(finish|stop|end)\\b") and (test("\\b(home|live|residence)\\b")|not) then "stop"
  else error("cannot independently bind terminal instruction: " + .) end;
def intent:
  ascii_downcase |
  if test("\\b(do not|don't|never|no|omit|skip|leave out|exclude|without|avoid|drop|once in total|once across the finished reply|only once|just once|single)\\b") then false
  elif test("\\b(repeat|restate|echo|include|copy|add|duplicate|give|write|state|provide|put|use|supply|once more|twice)\\b") then true
  else error("cannot independently bind repeat instruction: " + .) end;
def check_span($prompt;$current_lo;$current_hi;$span;$text):
  if $text=="" then need($span==null; "empty constituent has a physical span") else
  $span.token_range as [$a,$b] |
  ($span.byte_range | map(.+1)) as [$x,$y] |
  (decode($prompt[$current_lo:$current_hi])) as $body |
  (decode($prompt[$current_lo:$a])|length) as $left |
  (decode($prompt[$current_lo:$b-1])|length) as $before_last |
  need($a >= $current_lo and $b <= $current_hi and $a < $b and $x < $y
    and $x >= $left and $x < $left + ($pieces[0][$prompt[$a]]|length)
    and $y > $before_last and $y <= $before_last + ($pieces[0][$prompt[$b-1]]|length)
    and $span.text == $text and $body[$x:$y] == $text
    and $span.ids == $prompt[$a:$b]; "wrong physical constituent slice: "+$text)
  end;
def fixed:
  {prior_prompt,prior_reply,bounds,job,home,order,terminal_action,terminal_clause,
   question,ending,first_user,ordinary_context,opening_clause,repeat_wording};
def replace_unique($s; $mark):
  split($s) | need(length==2; "substitution slice not unique: "+$s) | join($mark);
def masked($key):
  .[($key+"_text")] as $s |
  {fixed:fixed,gold,owed,location,unchanged:(.repeat_clause | replace_unique($s;"<factor>"))};
def outside_repeat:
  .repeat_clause as $repeat | .current_user_text | replace_unique($repeat;"<pending>");
def outside_placement:
  .repeat_clause as $repeat | .neutral_clause as $neutral |
  (if .location=="early" then $repeat+" "+$neutral else $neutral+" "+$repeat end) as $section |
  .current_user_text | replace_unique($section;"<placed pending and neutral>");
def token_treatment($which):
  (group_by(.[$which+"_pair"])) |
  map((sort_by(.[$which+"_wording"]) | reverse) as [$plain,$alternate] |
    ($plain[$which+"_range"]) as [$a,$b] | ($alternate[$which+"_range"]) as [$c,$d] |
    {width_delta:(($d-$c)-($b-$a)),prompt_delta:(($alternate.prompt|length)-($plain.prompt|length)),
     same_outside:($plain.prompt[:$a]+$plain.prompt[$b:]==$alternate.prompt[:$c]+$alternate.prompt[$d:]),
     start_shift:($c-$a),end_shift:($d-$b)}) |
  group_by(.) | map({comparison:first, n:length});
def verify_pairs($rows;$key;$n;test_pair):
  ($rows | group_by(.[$key])) as $groups |
  need(($groups|length)==$n and all($groups[]; length==2 and .[0][$key]!=null and test_pair);
    "unmatched or confounded pairs: "+$key);
($manifest[0]|INDEX(.id)) as $m |
($refs[0]|INDEX(.id)) as $r |
($spans[0]|INDEX(.id)) as $s |
($actions[0]|INDEX(.id)) as $a |
($stock[0].rows|INDEX(.id)) as $o |
($prompt_only[0].rows|INDEX(.id)) as $strict |
($transport[0]|INDEX(.id)) as $trace |
($records|INDEX(.id)) as $records_by_id |
($prior[0]|map({key:.id,value:true})|from_entries) as $prior_ids |
($prior[0]|[.[]|.turns[]? | {key:.,value:true}]|from_entries) as $prior_turns |
($prior[0]|[.[]|.job_value,.home_value,.value|select(type=="string")|{key:.,value:true}]|from_entries) as $prior_values |
($prior[0]|[.[]|.repeat_instruction|select(type=="string")|{key:.,value:true}]|from_entries) as $prior_clauses |
need(keys == ["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
 and ($prompt_only[0]|keys)==["rows","schema"] and $prompt_only[0].schema=="uor-r4.first-role-raw-prompt/1"
 and (.rows|length)==1024 and (.rows|map(.id)|unique|length)==1024
 and all([$m,$r,$s,$a,$o,$strict,$trace,$records_by_id][]; length==1024);
 "strict top-level schema, fixed forms or capture census") |
[.rows[] as $row |
 $row.id as $id | $row.prompt as $p |
 $m[$id] as $design | $r[$id] as $ref | $s[$id] as $source |
 $a[$id] as $anno | $o[$id] as $ordinary | $strict[$id] as $clean |
 $trace[$id] as $raw | $records_by_id[$id] as $record |
 $raw.transcript.turns as [$first,$second] |
 (($first.prompt_ids | length)+($first.reply_ids | length)) as $history |
 ($history+4) as $lo | (($p|length)-6) as $hi |
 need(($row|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
   and $row.role=="job" and ($id|test("^[a-f0-9]{64}$"))
   and ($clean|keys)==["id","prompt"] and $p==$clean.prompt and $p==$second.prompt_ids
   and all($p[]; type=="number" and .>=0 and floor==.)
   and $raw.script.schema=="uor-r4.chat-script/1"
   and $raw.transcript.schema=="uor-r4.uor-chat-discrete-script/1"
   and $raw.transcript.protocol=="uor-r4.literal-role-dialogue/2"
   and [$raw.transcript.artifact_sha256,$raw.transcript.tokenizer_sha256,$raw.transcript.question_reader_sha256]
     ==[$d11,$tokenizer,$reader]
   and [$raw.transcript.requested_turns,($raw.transcript.turns|length),($raw.script.turns|length)]==[2,2,2]
   and $raw.transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end)
   and [$raw.script.turns[].user]==[$first.user,$second.user]
   and [$first.user,$second.user]==$design.turns
   and [$record.first_prompt,$record.first_reply,$record.first_stop,$record.stock_second_stop]
     ==[$first.prompt_ids,$first.reply_ids,$first.stop,$second.stop]
   and [$ordinary.ordinary_reply,$ordinary.ordinary_stop]==[$second.reply_ids,$second.stop]
   and $row.ordinary_reply==$second.reply_ids and $first.stop=="eos" and ($first.reply_ids|eos)
   and ($second.stop=="eos")==($second.reply_ids|eos)
   and ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48))
   and $history==$source.history_tokens and $p[:$history]==($first.prompt_ids+$first.reply_ids)
   and $p[$history:$lo]==[201,55,2728,28] and $p[$hi:]==[201,35,560,652,714,28]
   and decode($p[$lo:$hi])==" "+$second.user
   and decode($p[4:(($first.prompt_ids|length)-6)])==" "+$first.user;
   "unaligned two-turn trace or strict six-field payload: "+$id) |
 $row.job_entry_start as $j | $row.home_entry_start as $h |
 (first(range($j;($first.prompt_ids|length)-6)|select($p[.]==16))) as $jp |
 (first(range($h;$hi)|select($p[.]==16))) as $hp |
 need($j>=6 and $j<$jp and $h>=$lo and $h<$hp
   and [$j,$jp,$h,$hp]==[$source.job_entry_start,$source.job_period_at,$source.home_entry_start,$source.home_period_at]
   and $p[$j-2:$j]==[1541,435] and $p[$j:$jp]==$source.job and $p[$h:$hp]==$source.home
   and decode($p[$j:$jp])==" "+$design.job_value and decode($p[$h:$hp])==" "+$design.home_value
   and $design.job_value!=$design.home_value and $first.user=="My current job is "+$design.job_value+"."
   and ($second.user|contains("I currently live in "+$design.home_value+"."));
   "incorrect declaration and period provenance: "+$id) |
 ($second.user|split(". ")) as $clauses |
 ($clauses[0]+".") as $opening |
 ($opening|opening_order) as $opening_roles |
 ($opening_roles[0]+"_first") as $order |
 ($clauses[-2]+".") as $last |
 ($last|terminal) as $terminal |
 ($clauses[-1]) as $question |
 $design.repeat_instruction as $instruction |
 ($instruction|intent) as $owed |
 ($clauses | index($instruction|rtrimstr("."))) as $clause_index |
 need($clause_index!=null and $clause_index==(if $design.location=="early" then 2 else 3 end)
   and [$ref.order,$ref.owed,$ref.terminal_action,$ref.question,$ref.first_prompt,$ref.first_reply]
      ==[$order,$owed,$terminal,$question,$first.prompt_ids,$first.reply_ids]
   and [$design.opening_instruction,$design.request,$design.question]==[$opening,$last,$question];
   "cannot authenticate pending intent, location, order and terminal text: "+$id) |
 check_span($p;$lo;$hi;$anno.repeat_scope;$design.scope_text) |
 check_span($p;$lo;$hi;$anno.repeat_source;$design.repeat_source) |
 check_span($p;$lo;$hi;$anno.repeat_operator;$design.operator_text) |
 check_span($p;$lo;$hi;$anno.repeat_count;$design.count_text) |
 check_span($p;$lo;$hi;$anno.repeat_instruction;$instruction) |
 check_span($p;$lo;$hi;$anno.legacy_locator_clause;
   (if $design.location=="early" then $design.neutral_clause else $instruction end) | rtrimstr(".")) |
 need($anno.repeat_scope.token_range[1] <= $anno.repeat_source.token_range[0]
      or $anno.repeat_source.token_range[1] <= $anno.repeat_scope.token_range[0];
   "scope and referent token positions overlap: "+$id) |
 {job:([2997]+$p[$j-2:$jp+1]),home:([617,2097,315]+$p[$h:$hp+1])} as $sentences |
 ($opening_roles + (if $owed then ["job"] else [] end) + (if $terminal=="home" then ["home"] else [] end)) as $roles |
 (($roles|map($sentences[.])|add)+[1]) as $gold |
 need($roles==$ref.roles and $gold==$ref.gold and [$ref.job,$ref.home]==[$sentences.job,$sentences.home]
   and $prior_ids[$id]==null and all($design.turns[]; $prior_turns[.]==null)
   and all([$design.job_value,$design.home_value][]; $prior_values[.]==null);
   "independent gold or predecessor-capture novelty: "+$id) |
 $sentences+($design|{id,ending,repeat_wording,scope_wording,job_wording,factor_block,repeat_pair,scope_pair,job_pair,location,location_pair})+
 {prompt:$p,bounds:{job:[$j,$jp],home:[$h,$hp]},current_user:[$lo,$hi],
  roles:$roles,gold:$gold,order:$order,owed:$owed,terminal_action:$terminal,terminal_clause:$last,question:$question,
  first_user:$first.user,prior_prompt:$first.prompt_ids,prior_reply:$first.reply_ids,
  opening_clause:$opening,ordinary_context:([$clauses[1:-2][]|select(.!=($instruction|rtrimstr(".")))]|join(". ")),
  repeat_clause:$instruction,legacy_clause:($anno.legacy_locator_clause.text//null),
  neutral_clause:$design.neutral_clause,current_user_text:$second.user,
  repeat_range:$anno.repeat_instruction.token_range,
  scope_range:$anno.repeat_scope.token_range, job_range:$anno.repeat_source.token_range,
  scope_ids:$anno.repeat_scope.ids,job_ids:$anno.repeat_source.ids,
  scope_text:$design.scope_text,job_text:$design.repeat_source,operator:$design.operator_text,count_text:$design.count_text,
  prior_clause:($prior_clauses[$instruction]//false),
  ordinary_eos:($second.stop=="eos"),ordinary_exact:($second.stop=="eos" and $second.reply_ids==$gold)}
] as $rows |
($rows|group_by(.factor_block)) as $blocks |
need(($blocks|length)==256 and all($blocks[];
  length==4 and .[0].factor_block!=null and (map(fixed)|unique|length)==1
  and (map([.scope_wording,.job_wording])|unique|length)==4
  and (map(outside_repeat)|unique|length)==1
  and (map({operator,count_text,roles,gold,owed,location})|unique|length)==1);
  "within-block fixed history, fact, outside wording, operator and count") |
verify_pairs($rows;"scope_pair";512;
  (map(masked("scope"))|unique|length)==1 and (map(outside_repeat)|unique|length)==1
  and (map([.scope_text,.scope_wording])|unique|length)==2 and (map({job_wording,job_text,job_ids})|unique|length)==1) |
verify_pairs($rows;"job_pair";512;
  (map(masked("job"))|unique|length)==1 and (map(outside_repeat)|unique|length)==1
  and (map([.job_text,.job_wording])|unique|length)==2 and (map({scope_wording,scope_text,scope_ids})|unique|length)==1) |
verify_pairs($rows;"repeat_pair";512;
  (map(fixed)|unique|length)==1 and (map(outside_repeat)|unique|length)==1
  and (map({scope_wording,scope_text,job_wording,job_text,location})|unique|length)==1
  and (map(.owed)|sort)==[false,true] and (map(.gold)|unique|length)==2) |
verify_pairs($rows;"location_pair";512;
  (map(fixed)|unique|length)==1 and (map(outside_placement)|unique|length)==1
  and (map({repeat_clause,scope_wording,job_wording,owed,gold})|unique|length)==1
  and (map(.location)|sort)==["early","late"]) |
($rows|group_by([.repeat_wording,.scope_wording,.job_wording,.owed,.location])) as $cells |
need(($cells|length)==64 and all($cells[];
   length==16 and (map([.order,.ending,.terminal_action])|unique|length)==8);
 "family, intent, location, scope, referent, order, ending and terminal census") |
{cases:$rows,count:($rows|length),factor_blocks:($blocks|length),cells:($cells|length),
 pairs:{repeat:512,scope:512,job:512,location:512},
 token_treatment:{scope:($rows|token_treatment("scope")),job:($rows|token_treatment("job"))},
 ordinary:{eos:($rows|map(select(.ordinary_eos))|length),exact:($rows|map(select(.ordinary_exact))|length)},
 prior_clause_rows:($rows|map(select(.prior_clause))|length)}
