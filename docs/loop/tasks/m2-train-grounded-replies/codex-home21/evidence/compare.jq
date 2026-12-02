def n(f): map(select(f))|length;
def totals:
 {attempts:length,reached:n(.reached),inherited_exact:n(.a.exact),rebase_exact:n(.b.exact),
  gained:n(.b.exact and (.a.exact|not)),lost:n(.a.exact and (.b.exact|not)),
  first_wrong_moved_later:n(.a.first!=null and (.b.exact or .b.first>.a.first)),
  first_wrong_moved_earlier:n(.b.first!=null and (.a.exact or .a.first>.b.first)),
  same_first_wrong_offset_changed_token:n(.a.first!=null and .a.first==.b.first and .a.actual!=.b.actual),
  text_through_final_period:[n(.a.through_text),n(.b.through_text)],
  exact_pairs:(group_by(.pair_id)|map(select(length==2))|{inherited:n(all(.[];.a.exact)),rebase:n(all(.[];.b.exact))})};
def table: {all:totals,by_intent:(group_by(.intent)|map({key:.[0].intent,value:totals})|from_entries),
 by_wording_and_intent:(group_by([.wording,.intent])|map({wording:.[0].wording,intent:.[0].intent,counts:totals}))};
($red[0].rows|INDEX(.id)) as $other |
[.rows[] as $l | $other[$l.id] as $r | ["promoted","mixed","supplied_correct","supplied_swapped"][] as $mode |
 (if $mode=="mixed" and $l.intent=="stop" or $mode=="supplied_correct" then "correct"
 elif $mode=="supplied_swapped" then "swapped" else "baseline" end) as $state |
 {id:$l.id,pair_id:$l.pair_id,intent:$l.intent,reached:$l.reached,wording:$l.wording,mode:$mode,a:$l[$state],b:$r[$state]}]
|group_by(.mode)|map({key:.[0].mode,value:table})|from_entries
