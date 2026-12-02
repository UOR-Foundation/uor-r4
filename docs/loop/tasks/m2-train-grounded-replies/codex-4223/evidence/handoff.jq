def word: . as $id|if .==null then null elif .==1 then "<EOS>" else $pieces[0][$id]|implode end;
def location: if .==null then null else {index:.[0],expected:(.[1]|word),emitted:(.[2]|word),expected_source:.[3],source:.[4]} end;
def hist: group_by(.)|map({v:.[0],n:length});
($conditions[0]|INDEX(.id)) as $c|($rows[0]|INDEX(.id)) as $rows|
[.[]|.id as $id| $c[$id] as $t| $rows[$id].passes[-1] as $p| .baseline.passes[-1].home_handoff.event as $hh|
 {id,assertion:$t.assertion,competitor:$t.competitor,order:$t.mention_order,terminal:$t.terminal_action,fact:$t.fact_id,
  home:$t.home_entry_start,foil:$t.foil_entry_start,locator:.home_locator.admitted_start,
  handoff:($hh|if .==null then null else {index,status,token:(.token|word),expected_source,winning_copy_source,realized_source} end),
  winner:(if $hh==null then "no_event" elif $hh.winning_copy_source==null then "no_source" elif $hh.winning_copy_source==$t.home_entry_start then "home" elif $hh.winning_copy_source==$t.foil_entry_start then "foil" else "other" end),
  original_source_or_token:($p.physical_wrong|location),visible:($p.wrong|location),exact:$p.physical}] as $all|
{groups:($all|group_by([.assertion,.competitor,.order])|map({assertion:.[0].assertion,competitor:.[0].competitor,order:.[0].order,summary:(map([.winner,.handoff.status,.exact])|hist)})),
 examples:($all|map(select(.terminal=="home" and .fact==0 and (.assertion=="now" and .competitor=="negation" or .assertion=="my_home" and .competitor=="none"))))}
