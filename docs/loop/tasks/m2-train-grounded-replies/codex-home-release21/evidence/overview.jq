def policies: "baseline","copy","release","both";
def n(f): map(select(f))|length;
def frequency(f): map(f)|group_by(.)|map({value:.[0],n:length});
def counts($p):
 {attempts:length,reached:n(.reached),through_job:n(.arms[$p].through_job),home_entry:n(.arms[$p].entry!=null),
  complete_source_through_home_period:n(.arms[$p].full_addressed_span),through_home:n(.arms[$p].through_home),
  through_reference_text:n(.arms[$p].through_text),exact_through_eos:n(.arms[$p].exact),native_eos:n(.arms[$p].ended_eos),
  terminal:frequency(.arms[$p].terminal),
  earliest_wrong:(map(select(.arms[$p].first!=null))|frequency(.arms[$p].first)),
  contiguous_source_count:(map(select(.arms[$p].entry!=null))|frequency(.arms[$p].source_run))};
def snapshot($p): . as $group | {overall:counts($p),
 by_intent:(group_by(.intent)|map({key:.[0].intent,value:counts($p)})|from_entries),
 by_intent_wording:(group_by([.intent,.wording])|map({intent:.[0].intent,wording:.[0].wording,counts:counts($p)})),
 exact_pairs:(group_by(.pair_id)|{job_boundary:n(all(.[]|select(.intent!="extend");.arms[$p].exact)),
 home_boundary:n(all(.[]|select(.intent!="stop");.arms[$p].exact)),triplet:n(all(.[];.arms[$p].exact))})};
def phase($s):
 if $s.exact then "exact" elif $s.first==null then "unreached"
 elif $s.first<.job_boundary then "first job sentence"
 elif $s.first==.job_boundary then "after job period"
 elif $s.first<.job_boundary+3 then "home opening"
 elif $s.first<.home_boundary then "home value or period"
 elif $s.first==.home_boundary then "after home period" else "third sentence or terminal EOS" end;
def first_diff($p):
   map(. as $row | .arms.baseline as $o | .arms[$p] as $s |
      {intent,wording,id,old:($row|phase($o)),new:($row|phase($s)),
       old_index:$o.first,new_index:$s.first,old_expected:$o.expected,old_actual:$o.actual,
       new_expected:$s.expected,new_actual:$s.actual,old_piece:$o.actual_piece,new_piece:$s.actual_piece,
       old_terminal:$o.terminal,new_terminal:$s.terminal,all_ids_identical:($o.reply==$s.reply),
       direction:(if $o.exact==$s.exact and $o.first==$s.first then "same"
           elif $s.exact or ($o.first!=null and $s.first>$o.first) then "later" else "earlier" end)});
.rows as $r|{attempts:($r|length),triplets:.triplets,
 policies:(reduce policies as $p ({};.[$p]=($r|snapshot($p)))),
 paired:(reduce policies as $p ({};.[$p]=($r|first_diff($p)|{first_movement:frequency([.intent,.direction]),
      identical_replies:n(.all_ids_identical),transition:frequency([.intent,.wording,.old,.new,.old_actual,.new_actual])})))}
