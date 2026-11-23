def hist:group_by(.)|map({value:.[0],n:length});
def cases($m):
 map(. as $r|{id,repeat_pair,wording_group,family:.repeat_wording,order,owed,terminal_action,
   phrase:$m[.id].repeat_instruction,source_pair:[$m[.id].job_value,$m[.id].home_value],gold,
   arms:([("native","correct","swapped") as $a|.arms[$a][-1] as $p|
   {key:$a,value:{wrong:$p.wrong,exact:$p.exact,bit:$p.pending.bit,read:$p.pending.opportunity.branch,
    forced:$p.pending.intervention.consumption,release:$p.pending.opportunity.second_period,
    next:$p.after_two.emitted,observed:$p.reply,terminal:$p.terminal}}]|from_entries)});
($manifest[0]|INDEX(.id)) as $m|cases($m) as $all|
($all|group_by(.wording_group)|map(sort_by(.family))) as $groups|
{families:($groups[0]|map(.family)),
 profiles:[$groups|group_by([.[0].owed,.[0].order,.[0].terminal_action,map(.arms.native.bit),map(.arms.native.exact),map(.arms.correct.exact)])[]|
 {owed:first[0].owed,order:first[0].order,terminal:first[0].terminal_action,n:length,
 native_bits:first|map(.arms.native.bit),native_exact:first|map(.arms.native.exact),correct_exact:first|map(.arms.correct.exact)}],
 control_reply_invariance:[$groups|map([("native","correct","swapped") as $a|(map(.arms[$a].observed)|unique|length)])|hist[]],
 examples:[$all|group_by(.repeat_pair)|map(sort_by(.owed))|
 group_by([.[0].family,.[0].order,.[0].terminal_action,map(.arms.native.exact),map(.arms.correct.exact)])[]|
 first|map(del(.gold)|.arms|=with_entries(.value|=del(.observed)))]}
