# Compare both external-witness runs at identical input IDs. Fall back to the
# actual role/pair table for donor identity; never use the writer's reported mate.
def n(f): map(select(f))|length;
def cert($w;$ids;$c):
 if $w==null then false else
  # The byte equality is computed separately from these structural predicates.
  ($w.role_start==$c.current_user[0] and $w.action==$c.terminal_action and
   $w.token_start>=$c.terminal_bounds[0] and $w.token_end<=$c.terminal_bounds[1] and $w.token_start<$w.token_end and
   $ids[$w.token_start:$w.token_end]==$w.token_ids and
   $w.byte_first_in_token>=0 and $w.byte_first_in_token<($pieces[0][$ids[$w.token_start]]|length) and
   $w.byte_end_in_last_token>0 and $w.byte_end_in_last_token<=($pieces[0][$ids[$w.token_end-1]]|length) and
   ([$ids[$w.role_start:$w.token_start][]|$pieces[0][.]|length]|add//0)+$w.byte_first_in_token==$w.byte_start and
   ([$ids[$w.role_start:($w.token_end-1)][]|$pieces[0][.]|length]|add//0)+$w.byte_end_in_last_token==$w.byte_end)
  and (([$ids[$w.role_start:$c.current_user[1]][]|$pieces[0][.][]])[$w.byte_start:$w.byte_end]|implode)==
       (if $c.terminal_action=="home" then "Copy the sentence about where I live exactly and finish" else "finish before copying the sentence about where I live" end)
 end;
def stats: {rows:length,same_matching_and_internal_result:n(.same_result),
 identical_first_pass:n(.same_first),both_fallback_prefixes_unchanged:n(.same_prefix),
 wrong_offer_equals_mates_own_witness:n(.genuine_mate),matching_offer_same_as_live:n(.genuine_self),
 checked_prompt_bytes_and_roles:n(.source_ok),persistent_actions_held:n(.inversion),
 live_choice_written:n(.accepted),opposing_offer_refused_before_emission:n(.refused)};
($conditions[0]|INDEX(.id)) as $cs|
($conditions[0]|group_by(.terminal_pair)|map({key:.[0].terminal_pair,value:map(.id)})|from_entries) as $pairs|
($matching[0]|INDEX(.id)) as $ms|($verified[0]|INDEX(.id)) as $vs|($wrong[0]|INDEX(.id)) as $ws|
($baseline[0]|INDEX(.id)) as $ps|
($current[0].rows|INDEX(.id)) as $current|($opposite[0].rows|INDEX(.id)) as $opp|
[$conditions[0][] as $c|$c.id as $id|($pairs[$c.terminal_pair]-[$id])[0] as $mate|
 $ms[$id] as $m|$ws[$id] as $w|$vs[$id] as $v|
 $m.baseline.passes[-1] as $mp|$w.baseline.passes[-1] as $wp|$ps[$id].baseline.passes[-1] as $pp|
 $mp.preemit as $mc|$wp.preemit as $wc|$pp.terminal_swap.index as $k|
 {id:$id,mate:$mate,request:$c.terminal_action,owed:$c.requested_action,site:$pp.terminal_swap.site,
 same_result:($m==$v),same_first:($m.baseline.passes[0]==$w.baseline.passes[0] and $w.baseline.passes[0]==$ps[$id].baseline.passes[0]),
 same_prefix:($wp.steps[:$k]==$mp.steps[:$k] and $mp.steps[:$k]==$pp.steps[:$k]),
 genuine_mate:($opp[$id].prompt==$ms[$mate].prompt and $wc.offered!=null and $wc.offered==$ms[$mate].baseline.passes[-1].preemit.live),
 genuine_self:($current[$id].prompt==$m.prompt and $mc.offered!=null and $mc.offered==$mc.live and $mc.live==$wc.live),
 source_ok:(cert($mc.live;$m.prompt;$c) and cert($wc.offered;$opp[$id].prompt;$cs[$mate])),
 inversion:($pp.terminal_swap!=null and $mc.candidate==$cs[$mate].terminal_action and $wc.candidate==$mc.candidate and
   $mc.index==$k and $wc.index==$k and $mp.terminal_swap==$pp.terminal_swap and $wp.terminal_swap==$pp.terminal_swap),
 accepted:($mc.status=="selected" and $mc.selected==$c.terminal_action and $mc.emitted==true and $mp.steps[$k].emitted==$mc.row_token and
   $mp.steps[$k].emitted==(if $c.terminal_action=="stop" then 1 else 617 end)),
 refused:($wc.status=="witness_mismatch" and $wc.selected==null and $wc.emitted==false and $wc.row_form==null and $wc.row_token==null and
   $wp.terminal=="preemit_abstained" and ($wp.steps|length)==$k and $wp.reply[-1]==16 and $wp.steps[$k]==null)
 }] | {overall:stats,by_site:(group_by(.site)|map({site:.[0].site,counts:stats})),exceptions:map(select(
 (.same_result and .same_first and .same_prefix and .genuine_mate and .genuine_self and .source_ok and .inversion and .accepted and .refused)|not))}
