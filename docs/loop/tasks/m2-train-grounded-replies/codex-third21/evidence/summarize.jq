def n(f):map(select(f))|length;
def freq(f): map(f)|group_by(.)|map({value:.[0],n:length});
def stats:
 {n:length,exact_first:n(.passes[0].grade.exact),exact_returned:n(.passes[-1].grade.exact),text_returned:n(.passes[-1].grade.text_complete),
  reached_first:n(.passes[0].reached),reached_returned:n(.passes[-1].reached),retry:n((.passes|length)>1),
  returned_first_wrong:freq([.passes[-1].grade.first,.passes[-1].grade.wanted,.passes[-1].grade.got]),
  eligible:([.[]|select(.passes[-1].reached)]|{n:length,prefix_exact:n(.passes[-1].prior_prefix_exact),
   correct_boundary:n(.passes[-1].observed.emitted==.expected_at_lookup),exact:n(.passes[-1].grade.exact),
   first_relative:freq(.passes[-1] as $p|[if $p.grade.first==null then null else $p.grade.first-.third_boundary end,$p.grade.wanted,$p.grade.got]),
   boundary_emissions:freq([.passes[-1].lookup.outcome,.passes[-1].observed.emitted,.passes[-1].observed.source]),
   occupied:freq(.passes[-1].lookup.occupied),fourth_source_run:freq(.passes[-1].fourth_source_run),fourth_prefix:freq(.passes[-1].correct_fourth_prefix)})};
def view($title;$s;$c): ($native[0]|INDEX(.id)) as $native_idx| [$s[]|select(.intent=="stop")]+[$c[]|select(.intent=="continue")]| . as $all|
 {key:$title,value:{intents:(group_by(.intent)|map({key:.[0].intent,value:stats})|from_entries),
  matched:(group_by(.pair)|{n:length,exact_pairs:n(all(.[];.passes[-1].grade.exact)), reached_pairs:n(all(.[];.passes[-1].reached)),
  boundary_pairs:n(all(.[];.passes[-1].reached and .passes[-1].observed.emitted==.expected_at_lookup))}),
  movement_vs_native:($all|map(. as $row|$native_idx[$row.id].passes[-1].grade as $a|.passes[-1].grade as $b|
   {intent,movement:(if $a.exact and $b.exact then "exact_both" elif $b.exact then "became_exact" elif $a.exact then "lost_exact"
    elif $a.first==$b.first then "same_offset" elif $b.first>$a.first then "later" else "earlier" end)})|group_by(.intent)|map({key:.[0].intent,value:freq(.movement)})|from_entries)}};
[view("native";$native[0];$native[0]),view("stored-correct";$sn[0];$sh[0]),view("stored-swapped";$sh[0];$sn[0]),
 view("populated-correct";$pn[0];$ph[0]),view("populated-swapped";$ph[0];$pn[0])]|from_entries
