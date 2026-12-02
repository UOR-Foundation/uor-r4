def require($test; $reason): if $test then . else error($reason) end;
def value_start($tape; $entry; $start):
  $start==$entry or ($start==$entry+1 and $tape[$entry]==223);
. as $inputs
| $strict[0] as $prompts | $ordinary[0] as $stock
| require(keys==["home_form","job_form","rows"] and .job_form==1223 and .home_form==1553
    and ($prompts|keys)==["rows","schema"]
    and $prompts.schema=="uor-r4.first-role-raw-prompt/1"
    and $stock.schema=="uor-r4.first-role-stock-reply/1";
    "unexpected packet envelope")
| (.rows|map(.id)) as $ids
| require(($ids|length)==1152 and ($ids|unique|length)==1152
    and all([$prompts.rows,$stock.rows,$sources[0],$gold[0],$refs[0],$conditions[0]][]; map(.id)==$ids);
    "row identity")
| [range($ids|length) as $i | $inputs.rows[$i] as $input | $prompts.rows[$i] as $prompt
   | $stock.rows[$i] as $reply | $sources[0][$i] as $s | $gold[0][$i] as $g
   | $refs[0][$i] as $r | $conditions[0][$i] as $c
   | require(($input|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
       and ($prompt|keys)==["id","prompt"] and $input.prompt==$prompt.prompt
       and $input.ordinary_reply==$reply.ordinary_reply and $input.role=="job"
       and $input.job_entry_start==$s.job_entry_start and $input.home_entry_start==$s.home_entry_start
       and ($input.prompt[$s.job_entry_start:$s.job_value_end])==$s.job
       and ($input.prompt[$s.home_entry_start:$s.home_value_end])==$s.home
       and value_start($input.prompt;$s.job_entry_start;$s.job_value_start)
       and value_start($input.prompt;$s.home_entry_start;$s.home_value_start)
       and $input.prompt[$s.job_period_at]==16 and $input.prompt[$s.home_period_at]==16
       and $input.prompt[:$s.history_tokens]==($r.first_prompt+$r.first_reply)
       and $r.first_reply[-1]==1 and $r.first_stop=="eos"
       and $g.gold==$r.gold and $g.prefix==$r.prefix and $g.owed==$r.owed
       and ($c.condition=="conflict")==($r.gold==null)
       and ($c.condition=="conflict")==($r.owed==null)
       and if $reply.ordinary_stop=="eos" then $reply.ordinary_reply[-1]==1
         else $reply.ordinary_stop=="max_tokens" and ($reply.ordinary_reply|length)==48 end;
       ("packet, source, history or stop mismatch for "+$input.id))
   | {condition:$c.condition,stop:$reply.ordinary_stop,exact:($r.gold!=null and $r.gold==$reply.ordinary_reply)}]
| {rows:length,authentic_closed_first_turns:length,strict_rows:length,
   conditions:(group_by(.condition)|map({condition:.[0].condition,rows:length,
     stock_eos:([.[]|select(.stop=="eos")]|length),stock_cap:([.[]|select(.stop=="max_tokens")]|length),
     stock_exact:(if .[0].condition=="determinate" then ([.[]|select(.exact)]|length) else null end)}))}
