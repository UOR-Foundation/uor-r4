def hist: group_by(.)|map({value:.[0],n:length});
def count_where(f): map(select(f)) | length;
def loc($words):
 if .==null then null else . as $a |
 {index:.[0],expected:.[1],emitted:.[2],expected_piece:($words[($a[1]//0)]|implode),emitted_piece:(if $a[2]==null then null else $words[$a[2]]|implode end)}
 + (if length==5 then {expected_address:.[3],observed_address:.[4]} else {} end) end;
def summary:
 {rows:length,exact_first:count_where(.first_exact), exact_returned:count_where(.returned_exact),
 text_exact:count_where(.text_exact), retry:count_where(.retry), original_home_period_released:count_where(.period_release),
 visible_offsets:(map(.visible.index|select(.!=null))|hist),source_or_token_offsets:(map(.physical.index|select(.!=null))|hist),
 handoffs:(map(.event.status)|hist)};
($conditions[0]|INDEX(.id)) as $c | ($refs[0]|INDEX(.id)) as $g |
($raw[0]|INDEX(.id)) as $o | $pieces[0] as $v |
map(. as $r | $o[.id] as $raw | $g[.id] as $ref | $c[.id] as $cond |
  $raw.baseline.passes[-1] as $p | $p.home_handoff.event as $ev |
  if .locator.admitted_start!=.home or .locator.candidate.value_end!=.home_end or
    .home>=$cond.foil_entry_start or $raw.prompt[.home]!=$raw.prompt[$cond.foil_entry_start]
    or (.passes|length)==0 then error("reader or capture disagreement: "+.id) else
  {id, pair:$cond.terminal_pair, question:$ref.second_user, terminal:.stop, assertion:$cond.assertion, foil:$cond.competitor,
   home:.home,home_period:.home_end,rival:$cond.foil_entry_start,first_exact:.passes[0].physical,returned_exact:.passes[-1].physical,
   text_exact:.passes[-1].exact,retry,physical:(.passes[-1].physical_wrong|loc($v)),visible:(.passes[-1].wrong|loc($v)),
   event:$ev,first_value:(if $ev.index==null then null else $p.steps[$ev.index]|{index,emitted,source,action} end),
   cursor_source_trace:(if $ev.index==null then [] else [$p.steps[$ev.index:($ev.index+$r.home_end-$r.home+1)][]|.source] end),
   period_release:($p.home_handoff.period.action=="released" and $p.home_handoff.period.emitted==16 and $p.home_handoff.period.source==.home_end)}
  end) as $rows |
{all:($rows|summary),both_exact_pairs:($rows|group_by(.pair)|map(if length!=2 or (map(.terminal)|unique|length)!=2 then error("invalid terminal pair") else all(.[];.returned_exact) end)|count_where(.)),by_terminal:($rows|group_by(.terminal)|map({terminal:.[0].terminal,result:summary})),
 by_foil:($rows|group_by(.foil)|map({foil:.[0].foil,result:summary})),examples:($rows|group_by([.foil,.terminal])|map(.[0]))}
