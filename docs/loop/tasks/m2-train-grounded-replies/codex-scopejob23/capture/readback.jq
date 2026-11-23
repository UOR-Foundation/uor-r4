def require($ok; $reason): if $ok then . else error($reason) end;
def valid_span($span;$text;$tape;$fence):
  $span.byte_range as [$b,$e] | $span.token_range as [$l,$r] |
  0<=$b and $b<$e and $e<=($text|length) and $text[$b:$e]==$span.text and
  $fence[0]<=$l and $l<$r and $r<=$fence[1] and $tape[$l:$r]==$span.ids;
def eos: length>0 and .[-1]==1 and all(.[:-1][]; .!=1);
def min_max: {min:min,max:max};
($man[0]|INDEX(.id)) as $design |
($gold[0]|INDEX(.id)) as $ref |
($history[0]|INDEX(.id)) as $captured |
($source[0]|INDEX(.id)) as $sources |
($orders[0]|INDEX(.id)) as $bound |
($ordinary[0].rows|INDEX(.id)) as $stop |
($relations[0].rows|INDEX(.id)) as $relation |
($action[0]|INDEX(.id)) as $actions |
($records|INDEX(.id)) as $transport |
require(($strict[0]|keys)==["rows","schema"] and $strict[0].schema=="uor-r4.first-role-raw-prompt/1"
  and ($strict[0].rows|length)==1024 and ($strict[0].rows|map(.id)|unique|length)==1024
  and all($strict[0].rows[]; keys==["id","prompt"] and (.id|type)=="string"
      and (.prompt|type)=="array" and all(.prompt[]; type=="number" and .>=0 and floor==.));
  "strict label-free prompt input") |
($strict[0].rows|INDEX(.id)) as $prompt_only |
require(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
  and (.rows|length)==1024 and (.rows|map(.id)|unique|length)==1024
  and all([$design,$ref,$captured,$sources,$bound,$stop,$relation,$actions,$transport][]; length==1024);
  "strict packet schema and 1024 joined cases") |
[.rows[] |
  .id as $id | .prompt as $prompt | $design[$id] as $m | $ref[$id] as $g |
  $captured[$id] as $h | $sources[$id] as $s | $bound[$id] as $b | $stop[$id] as $stop_row |
  $relation[$id] as $r | $actions[$id] as $a | $transport[$id] as $tr |
  $m.turns[1] as $text | [$s.history_tokens+4,($prompt|length)-6] as $fence |
  require(keys==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
    and .role=="job" and $prompt_only[$id]=={id:$id,prompt:$prompt} and ([.job_entry_start,.home_entry_start]==[$s.job_entry_start,$s.home_entry_start]);
    "strict six-field writer row "+$id) |
  require(($prompt[:$s.history_tokens]==($h.first_prompt+$h.first_reply))
    and $prompt[$s.history_tokens:$fence[0]]==[201,55,2728,28]
    and $prompt[$fence[1]:]==[201,35,560,652,714,28]
    and $m.turns[0]==$h.first_user and $h.first_reply==$tr.first_reply and ($h.first_reply|eos)
    and $h.first_stop=="eos" and .ordinary_reply==$stop_row.ordinary_reply
    and $stop_row.ordinary_stop==$tr.stock_second_stop
    and (if $stop_row.ordinary_stop=="eos" then .ordinary_reply|eos
      else $stop_row.ordinary_stop=="max_tokens" and (.ordinary_reply|length)==48 and all(.ordinary_reply[]; .!=1) end);
    "stock history or second-turn outcome mismatch "+$id) |
  require($b.current_user=={byte_range:[0,($text|length)],token_range:$fence}
    and valid_span($b.instruction;$text;$prompt;$fence)
    and $b.instruction.text==$m.opening_instruction
    and ([$b.mention_first,$b.mentions[0].role,$m.mention_first,$g.mention_first]|unique|length)==1
    and $b.mentions[0].byte_range[0]<$b.mentions[1].byte_range[0]
    and ([$b.wording_group,$m.wording_group,$g.wording_group]|unique|length)==1
    and ([$b.order_pair,$m.order_pair,$g.order_pair]|unique|length)==1
    and ($b.bindings|map({ordinal,role}))==[{ordinal:1,role:$g.roles[0]},{ordinal:2,role:$g.roles[1]}]
    and ($b.bindings|map(.role_span)|sort_by(.byte_range[0]))==$b.mentions
    and all($b.bindings[];
      valid_span(.role_span;$text;$prompt;$fence) and valid_span(.ordinal_span;$text;$prompt;$fence)
      and .role==.role_span.role and .entry_start==$s[(.role+"_entry_start")]
      and (.ordinal_span.text as $phrase |
        if .ordinal==1 then $phrase=="sentence one" or $phrase=="first sentence"
        else $phrase=="sentence two" or $phrase=="second sentence" end));
    "verified current-user role/ordinal coordinates and physical bindings "+$id) |
  require($prompt[$s.job_entry_start:$s.job_period_at]==$s.job
    and $prompt[$s.home_entry_start:$s.home_period_at]==$s.home
    and $prompt[$s.job_period_at]==16 and $prompt[$s.home_period_at]==16
    and $r.relation.ids==$r.decoy.ids and $r.connector.token_range[1]==$s.job_entry_start
    and $r.decoy_next.id!=$r.connector.ids[0]
    and [$a.owed,$a.terminal_action]==[$g.owed,$g.terminal_action]
    and [$g.variant,$g.variant_pair]==[$m.variant,$m.variant_pair]
    and $g.gold==([$g.roles[] as $role | $g[$role][]]+[1]);
    "original job, home, source periods and independent through-EOS gold "+$id) |
  require(all([$a.repeat_instruction,$a.repeat_scope,$a.repeat_operator,$a.repeat_source,
       $a.terminal_instruction,$a.legacy_locator_clause][]; valid_span(.;$text;$prompt;$fence))
    and all([$a.repeat_count,$a.repeat_negator][] | select(.!=null); valid_span(.;$text;$prompt;$fence))
    and $a.repeat_instruction.text==$m.repeat_instruction and $a.repeat_scope.text==$m.scope_text
    and $a.repeat_operator.text==$m.operator_text and $a.repeat_source.text==$m.repeat_source
    and ($a.repeat_count.text // "")==$m.count_text and $a.repeat_negator.text==$m.repeat_negator
    and $a.terminal_instruction.text==$m.request
    and all([$a.repeat_scope,$a.repeat_operator,$a.repeat_source,$a.repeat_count,$a.repeat_negator][]|select(.!=null);
       $a.repeat_instruction.byte_range[0]<=.byte_range[0] and .byte_range[1]<=$a.repeat_instruction.byte_range[1])
    and (if $m.repeat_wording=="held_b" then $a.repeat_source.byte_range[1]<=$a.repeat_scope.byte_range[0]
      else $a.repeat_scope.byte_range[1]<=$a.repeat_source.byte_range[0] end);
    "addressed scope, referent, command, count and polarity "+$id) |
  require($a.repeat_instruction.byte_range[1]<$a.terminal_instruction.byte_range[0]
    and $a.legacy_locator_clause.byte_range[1]<$a.terminal_instruction.byte_range[0]
    and (if $m.location=="early" then $a.legacy_locator_clause.text==($m.neutral_clause|rtrimstr("."))
           and $a.repeat_instruction.byte_range[1]<$a.legacy_locator_clause.byte_range[0]
         else $a.legacy_locator_clause.text==($m.repeat_instruction|rtrimstr("."))
           and $a.legacy_locator_clause.byte_range[0]==$a.repeat_instruction.byte_range[0] end)
    and ([$m.scope_wording,$m.job_wording,$m.location,$m.factor_block,$m.scope_pair,$m.job_pair,$m.location_pair]
      ==[$a.scope_wording,$a.job_wording,$a.location,$a.factor_block,$a.scope_pair,$a.job_pair,$a.location_pair])
    and ([$m.scope_wording,$m.job_wording,$m.location,$m.factor_block,$m.scope_pair,$m.job_pair,$m.location_pair]
      ==[$g.scope_wording,$g.job_wording,$g.location,$g.factor_block,$g.scope_pair,$g.job_pair,$g.location_pair]);
    "legacy positional locator and factorial labels "+$id) |
  {id:$id, order:$g.order, wording_group:$g.wording_group, repeat_wording:$g.repeat_wording,variant:$g.variant,variant_pair:$g.variant_pair,
   owed:$g.owed,terminal_action:$g.terminal_action, order_pair:$g.order_pair,
   repeat_pair:$g.repeat_pair,terminal_pair:$g.terminal_pair, cube:$g.cube, wording:$g.wording,stratum:$g.stratum,
   location:$g.location, location_pair:$g.location_pair, factor_block:$g.factor_block, scope_pair:$g.scope_pair, job_pair:$g.job_pair,
   scope_wording:$g.scope_wording, job_wording:$g.job_wording, ending:$g.ending, ending_pair:$g.pair,
   scope_span:$a.repeat_scope,job_span:$a.repeat_source, legacy_correct:($g.location=="late"),
   first_prompt:$h.first_prompt,first_reply:$h.first_reply,source:($s|del(.id)),gold:$g.gold,
   ordinary_eos:($stop_row.ordinary_stop=="eos"),ordinary_exact:(.ordinary_reply==$g.gold),
   gold_len:($g.gold|length), prompt_len:($prompt|length),same_id_rivals:($r.rivals|length)}
] as $cases |
require(all(($cases|group_by(.cube))[];
    length==256 and (map({first_prompt,first_reply,source})|unique|length)==1);
  "matched cubes retain genuine history and physical declaration addresses") |
($cases|group_by(.wording_group)) as $wg |
($cases|group_by(.repeat_pair)) as $rp |
($cases|group_by(.scope_pair)) as $sp |
($cases|group_by(.job_pair)) as $jp |
($cases|group_by(.location_pair)) as $lp |
($cases|group_by(.order_pair)) as $op |
($cases|group_by(.terminal_pair)) as $tp |
require(($wg|length)==256 and all($wg[];
    length==4 and (map({gold,order,source,owed,terminal_action,first_prompt,first_reply})|unique|length)==1)
  and ($rp|length)==512 and all($rp[];
    length==2 and (map(.owed)|sort)==[false,true] and (map(.gold)|unique|length)==2
    and (map({order,source,terminal_action,repeat_wording,variant,first_prompt,first_reply})|unique|length)==1)
  and ($sp|length)==512 and all($sp[];
    length==2 and (map(.scope_wording)|sort)==["alternate","plain"]
    and (map(.job_span|{text,ids})|unique|length)==1
    and (map({gold,source,first_prompt,first_reply})|unique|length)==1)
  and ($jp|length)==512 and all($jp[];
    length==2 and (map(.job_wording)|sort)==["alternate","familiar"]
    and (map(.scope_span|{text,ids})|unique|length)==1
    and (map({gold,source,first_prompt,first_reply})|unique|length)==1)
  and ($lp|length)==512 and all($lp[];
    length==2 and (map(.location)|sort)==["early","late"]
    and (map({gold,source,first_prompt,first_reply})|unique|length)==1)
  and ($op|length)==512 and ($tp|length)==512;
  "equivalent wording groups and opposed repeat pairs preserve physical addresses and history") |
{rows:($cases|length),first_stock_eos:($cases|length),
 second_stock_eos:($cases|map(select(.ordinary_eos))|length),
 second_stock_max_tokens:($cases|map(select(.ordinary_eos|not))|length),
 stock_exact:($cases|map(select(.ordinary_exact))|length),
 original_source_and_decoy_bound:($cases|length),
 verified_current_user_fences:($cases|length),verified_physical_bindings:($cases|length)*2,
 distinct_decoy_count_per_row:($cases|group_by(.same_id_rivals)|map({same_id_rivals:.[0].same_id_rivals,rows:length})),
 gold_tokens:($cases|map(.gold_len)|min_max),prompt_tokens:($cases|map(.prompt_len)|min_max),
 factor_blocks:($wg|length),scope_pairs:($sp|length),job_pairs:($jp|length),location_pairs:($lp|length),
 legacy_locator_at_pending:($cases|map(select(.legacy_correct))|length),
 legacy_locator_at_neutral:($cases|map(select(.legacy_correct|not))|length),
 opposite_order_pairs:($op|length),repeat_pairs:($rp|length),
 terminal_pairs:($cases|map(.terminal_pair)|unique|length),
 stock_by_factor:($cases|group_by([.owed,.location,.scope_wording,.job_wording])|
    map({owed:.[0].owed,location:.[0].location,scope_wording:.[0].scope_wording,job_wording:.[0].job_wording,rows:length,
       eos:(map(select(.ordinary_eos))|length),exact:(map(select(.ordinary_exact))|length)}))}
