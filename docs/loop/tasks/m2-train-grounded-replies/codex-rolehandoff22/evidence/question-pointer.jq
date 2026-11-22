def hist:group_by(.)|map({value:.[0],n:length});
($gold[0]|INDEX(.id)) as $refs|
[.[]|. as $r|.baseline.passes|to_entries[]|.key as $attempt|.value as $p|
 $p.role_handoff.release.index as $release|select($release!=null)|
 $p.steps[$release+1] as $s|($s.source) as $at|
 {id:$r.id,ending:$refs[$r.id].ending,attempt:$attempt,release:$release,
  output:$s.index,expected:$refs[$r.id].job[1],token:$s.emitted,source:$at,
  ordinary_prompt_length:($r.prompt|length),source_at_final_question_word:(
    $at!=null and $at==($r.prompt|length)-8 and $r.prompt[$at]==$s.emitted and $r.prompt[$at+1]==33
    and $s.emitted==(if $refs[$r.id].ending=="now" then 960 else 2911 end)),
  form:$s.form,entry:$s.entry,terminal:$p.terminal,last_index:$p.exhaustion.index,reply_len:($p.reply|length)}]|
 {groups:[group_by(.attempt)[]|{attempt:.[0].attempt,n:length,forms:(map([.form,.entry])|hist),
   bound_to_question:map(select(.source_at_final_question_word))|length,
   token_mismatches:(map([.expected,.token])|hist),endings:(map(.terminal)|hist),
   emitted_length:(map(.reply_len)|[min,max]),exhaustion_at_end:map(select(.last_index==.reply_len))|length}],
  example:.[0]}
