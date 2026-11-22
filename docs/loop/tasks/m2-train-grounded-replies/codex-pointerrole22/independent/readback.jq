def require($condition; $message):
  if $condition then . else error($message) end;
def miss($actual; $expected; $start):
  first(range($start; ([($actual|length), ($expected|length)]|max)) as $i |
    select($actual[$i] != $expected[$i]) | $i) // null;
def step($p; $i):
  if $i == null then null else $p.steps[$i] end;
def first_unresolved:
  first(.miss_events[] | select(.resolution == "unresolved")) // null;
def address_role($source; $prompt_end; $q):
  if $source==null then "none"
  elif $source >= $prompt_end then "generated_assistant"
  elif $source >= $q.question_start and $source < $q.question_end then "current_user_question"
  else "other_prompt" end;
def decision($p; $i; $prompt_end; $q):
  if $i == null then null else
    (first($p.job_carry.decisions[] | select(.index==$i)) // null) as $carry |
    step($p;$i) as $step |
    {index:$i,step:$step,source_role:address_role($step.source;$prompt_end;$q),
      lookup:$carry.lookup,carry_history:$carry.local_history_before,
      misses:[$p.miss_events[]|select(.index==$i)|{index,form,entry,slot,rank,right,wrong,resolution,dependency}]}
  end;
def without_new_trace:
  .baseline.passes[].form_order.event |= (
    del(.user_span,.assistant_sentence,.assistant_address,.assistant_back,.assistant_in_trained_family,.assistant_native_addressable) |
    .rows[] |= del(.blocked_slots,.bound_slot));
def inspect_pass($prompt; $g; $roles; $q; $mode; $pass):
  . as $p |
  .form_order.event as $e |
  .job_carry.decisions[0].lookup as $lookup |
  ($g.job|length) + ($g.home|length) + 1 as $index |
  .steps[$index] as $target |
  ($e.rows[] | select(.pair == [0,1])) as $candidates |
  ($candidates.prior[] | select(.original_slot == 0)) as $ptr |
  ($candidates.prior[] | select(.original_slot == 1)) as $literal |
  ($candidates.effective | map(select(.original_slot == 0)) | first) as $effective_ptr |
  ($candidates.effective | map(select(.original_slot == 1)) | first) as $effective_literal |
  ($prompt|length) as $prompt_end |
  $prompt + .reply[:$index] as $tape |
  $prompt + .reply as $full_tape |
  ($prompt_end+1) as $previous_job |
  miss(.reply; $g.gold; 0) as $wrong |
  miss(.reply; $g.gold; $index+1) as $after |
  require(.reply==[.steps[].emitted] and (.terminal!="eos" or .reply[-1]==1); $g.id+" raw reply/terminal derivation") |
  require(all(.steps[];
    .raw[22]==.emitted and .raw[16:21]==.entry and
    .raw[21]==(.source//4294967295) and
    (.source==null or (.source < $prompt_end+.index and $full_tape[.source]==.emitted)) and
    .incoming_cursor==(if .index==0 then null else $p.steps[.index-1].source end));
    $g.id+" full-stream address or cursor readback") |
  require(.reply[:$index]==$g.gold[:$index] and $target.index==$index and $e.decision.index==$index and
    $lookup.index==$index and $target.form==1223; $g.id+" boundary") |
  require($e.user_span==[$q.question_start,$q.question_end] and $ptr.source==$roles.terminal_address and $ptr.source >= $roles.current_user_range[0] and
    $ptr.source < $roles.current_user_range[1] and
    $prompt[$ptr.source]==$roles.terminal_token and $ptr.token==$roles.terminal_token and
    $literal.token==1541 and $literal.source==null and
    $ptr.right==$literal.right and $ptr.wrong==$literal.wrong;
    $g.id+" native evidence, terminal role or literal") |
  require($target.emitted==$e.emitted_token and $target.source==$e.emitted_source and
    ($target.source==null or $tape[$target.source]==$target.emitted); $g.id+" physical target readback") |
  require($target.emitted==$e.winner.token and $target.source==$e.winner.source and
    $target.entry==$e.winner.entry and $target.raw[16:21]==$e.winner.entry and
    ($target.raw[21]==(if $e.winner.source==null then 4294967295 else $e.winner.source end)) and
    $target.raw[22]==$e.winner.token; $g.id+" winner vs realized step") |
  require(
    if $mode=="native" then $e.winner.original_slot==0 and $e.winner.source==$ptr.source and $ptr.rank==0
    elif $mode=="block" then $e.winner.original_slot==1 and $target.source==null and $target.stock_source==null and
      $target.emitted==1541 and ($effective_ptr.entry==[0,0,0,0,0] and $effective_ptr.source==null and $effective_ptr.token==null) and ($candidates.blocked_slots|index(0)!=null)
    elif $mode=="assistant" then
      $e.winner.original_slot==0 and $e.winner.source==$previous_job and $effective_ptr.source==$previous_job and
      $target.emitted==1541 and $p.steps[$previous_job-$prompt_end].emitted==1541 and
      $p.reply[:($g.job|length)]==$g.job and
      $effective_ptr.right==$ptr.right and $effective_ptr.wrong==$ptr.wrong and $effective_ptr.rank==0 and
      $e.assistant_address==$previous_job and $e.assistant_sentence==[$prompt_end,$prompt_end+($g.job|length)] and
      $e.assistant_back==$prompt_end+$index-$previous_job-1 and ($e.assistant_in_trained_family==($e.assistant_back<16)) and $e.assistant_native_addressable==false and
      $candidates.bound_slot==0
    else false end;
    $g.id+" intervention readback "+$mode) |
  require($effective_literal.entry==$literal.entry and $effective_literal.right==$literal.right and
    $effective_literal.wrong==$literal.wrong; $g.id+" literal changed") |
  require(all($e.rows[]; all((.blocked_slots//[])[]; .==0)); $g.id+" another slot was blocked") |
  {pass:$pass,discarded,empty_read,exact:(.terminal=="eos" and .reply==$g.gold),terminal,reply,exhaustion,
   first_wrong:{offset:$wrong,gold:(if $wrong==null then null else $g.gold[$wrong] end),step:step($p;$wrong)},
   next:{gold:$g.gold[$index+1],decision:decision($p;$index+1;$prompt_end;$q)},
   downstream:{offset:$after,gold:(if $after==null then null else $g.gold[$after] end),step:step($p;$after),
     previous:(if $after==null then null else step($p;$after-1) end),
     decision:decision($p;$after;$prompt_end;$q)},
   first_unresolved:first_unresolved,
   boundary:{target:$index,source:$target.source,token:$target.emitted,prior_pointer:$ptr,prior_literal:$literal,
     effective_pointer:$effective_ptr,effective_literal:$effective_literal,winner:$e.winner,event:$e,step:$target}};
def require_passes:
  require((.baseline.passes|length)>0 and .baseline.reply==.baseline.passes[-1].reply and
    (.baseline.passes[-1].discarded|not); .id+" unfaithful retained pass");
($gold[0]|INDEX(.id)) as $refs |
($roles[0]|INDEX(.id)) as $spans |
($questions[0]|INDEX(.id)) as $current |
($writer[0].rows|INDEX(.id)) as $inputs |
($prior[0]|INDEX(.id)) as $preceding |
($block[0]|INDEX(.id)) as $blocked |
($assistant[0]|INDEX(.id)) as $assisted |
[.,$block[0],$assistant[0]] as $arms | $arms |
require(all(.[];length==($refs|length) and (map(.id)|unique|length)==length); "coverage or duplicate IDs") |
$arms[0] |
map(. as $n | $refs[$n.id] as $g | $spans[$n.id] as $s |
  $inputs[$n.id] as $w | $blocked[$n.id] as $b | $assisted[$n.id] as $a |
  require(($n|without_new_trace)==$preceding[$n.id]; $n.id+" prior native raw replay mismatch") |
  require($g!=null and $s!=null and $w.prompt==$n.prompt and $b.prompt==$n.prompt and $a.prompt==$n.prompt;
    $n.id+" unmatched row or prompt") |
  $current[$n.id] as $q |
  require($q.question_start >= $s.current_user_range[0] and $q.question_end <= $s.current_user_range[1] and
    $n.prompt[$q.question_start:$q.question_end]==$q.question_token_ids and
    ($q.question_text|sub("^ +";""))==$g.question and $s.terminal_address==$q.question_end-2 and
    $n.prompt[$q.question_end-1]==33; $n.id+" genuine current question address mismatch") |
  require($g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);
    $n.id+" invalid intended reply decomposition") |
  [$n,$b,$a] | map(require_passes) |
  ($g.job|length) + ($g.home|length) + 1 as $index |
  ([ $n,$b,$a ] | map([.baseline.passes[] | .steps[:$index]]) | transpose |
    map(map(select(.!=null)) | (unique|length)==1) | all) as $full_prefix_match |
  require($full_prefix_match; $n.id+" full raw prefix steps differ") |
  {id:$n.id,ending:$g.ending,intent:$g.intent,pair:$g.pair,wording:$g.wording,
    native:[$n.baseline.passes|to_entries[]|.key as $p|.value|inspect_pass($n.prompt;$g;$s;$q;"native";$p)],
    block:[$b.baseline.passes|to_entries[]|.key as $p|.value|inspect_pass($n.prompt;$g;$s;$q;"block";$p)],
    assistant:[$a.baseline.passes|to_entries[]|.key as $p|.value|inspect_pass($n.prompt;$g;$s;$q;"assistant";$p)]} |
  require((.native|length)==($n.baseline.passes|length) and
    (.block|length)==($b.baseline.passes|length) and
    (.assistant|length)==($a.baseline.passes|length); $n.id+" pass elided from scorer"))
