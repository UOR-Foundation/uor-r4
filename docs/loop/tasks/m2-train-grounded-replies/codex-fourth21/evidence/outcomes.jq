def n(f): map(select(f))|length;
def freq(f): map(f)|group_by(.)|map({value:.[0],n:length});
def stats:
 {n:length,exact_first:n(.passes[0].grade.exact),exact:n(.passes[-1].grade.exact),
   text:n(.passes[-1].grade.text_complete),third:n(.passes[-1].third!=null),opened:n(.passes[-1].opened),
   retries:n((.passes|length)>1),first_errors:freq([.passes[-1].grade.first,.passes[-1].grade.wanted,.passes[-1].grade.got]),
   among_fourth:([.[]|select(.passes[-1].opened)]|{n:length,exact:n(.passes[-1].grade.exact),text:n(.passes[-1].grade.text_complete),
    matches_surface:n(.passes[-1].correct_values),matches_addresses:n(.passes[-1].correct_addresses),source_tokens:(map(.passes[-1].sourced_tokens)|add//0),
    attempted_source_tokens:(map(.passes[-1].fourth_span|length)|add//0),
    after_expected_period:freq([.passes[-1].after_period.token,.passes[-1].after_period.source]),
    first_relative:freq(.passes[-1] as $p|[if $p.grade.first!=null then $p.grade.first-$p.third else null end,$p.grade.wanted,$p.grade.got])})};
def view($name;$rows;$base):
 ($base|INDEX(.id)) as $idx|
 {key:$name,value:{by_intent:($rows|group_by(.intent)|map({key:.[0].intent,value:stats})|from_entries),
  both_exact:($rows|group_by(.pair)|n(all(.[];.passes[-1].grade.exact))),
  pair_reached:($rows|group_by(.pair)|n(all(.[];.passes[-1].third!=null))),
  movement:($rows|map(. as $r|$idx[$r.id].passes[-1].grade as $o|.passes[-1].grade as $s|
    {intent,change:(if $o.exact and $s.exact then "exact_both" elif $s.exact then "became_exact" elif $o.exact then "lost_exact"
       elif $s.first>$o.first then "later" elif $s.first<$o.first then "earlier" else "same_offset" end)})|group_by(.intent)|map({key:.[0].intent,value:freq(.change)})|from_entries)}};
. as $all|[($all|keys[]) as $p|view($p;$all[$p];$all.base)]|from_entries
