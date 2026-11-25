include "raw";

def count($rows; condition): [$rows[]|select(condition)]|length;
def phase($p): if $p=="returned" then if .returned==null then null else .[.returned] end else .[$p] end;
def key: [.cohort,.arm,.id]|join("/");
def arm_names:
  ["stock","baseline"] + [["native","job","home"][] as $source |
     ["native","correct","swapped"][] | $source+"-"+.];
def partner($index; $arm): $index[[.cohort,$arm,.id]|join("/")];
def raw_shape: {words,ids,stop,steps};
def entire_pass_equal($a;$b):
  ($a==null)==($b==null) and ($a|raw_shape)==($b|raw_shape);
def raw_equal($a;$b):
  $a.earlier==$b.earlier and $a.prompt==$b.prompt and $a.returned==$b.returned and
  all(["first","retry"][]; . as $p | entire_pass_equal($a[$p];$b[$p]));
def first_delta($a;$b):
  first(range(0; ([$a,$b]|map(length)|max)) as $i | select($a[$i]!=$b[$i]) | $i) // null;
def comparison($a;$b;$p;$key):
  $a[$p] as $trial | $b[$p] as $base |
  ($trial[$key].at//$base[$key].at) as $at |
  first_delta($base.words;$trial.words) as $delta |
  {attempt:$p,at:$at,word_difference:$delta,token_difference:first_delta($base.ids;$trial.ids),
   same_prefix:($trial!=null and $base!=null and $trial.words[:$at]==$base.words[:$at]),
   whole_pass_equal:entire_pass_equal($trial;$base),
   base_steps:$base.steps,trial_steps:$trial.steps,base_stop:$base.stop,trial_stop:$trial.stop,
   base_exact:$base.exact,trial_exact:$trial.exact,
   base_read:(if $at==null then null else {id:$base.words[$at][22],source:($base.words[$at][21]|address)} end),
   trial_read:(if $at==null then null else {id:$trial.words[$at][22],source:($trial.words[$at][21]|address)} end),
   base_event:$base[$key],trial_event:$trial[$key]};
def rollup($kind): group_by(.)|map({($kind):.[0],n:length});
def phase_summary($rows;$p):
  [$rows[]|phase($p)] as $passes |
  [$rows[]|select(.cohort=="fresh" and .pair!=null)] | group_by(.pair) as $pairs |
  {scheduled:($rows|length), reached:count($passes;.!=null), exact:count($passes;.exact==true),
   stops:count($rows;.completion=="stop" and (phase($p).exact==true)),
   home_replies:count($rows;.completion=="home" and (phase($p).exact==true)),
   pairs:($pairs|length), exact_pairs:count($pairs;all(.[];phase($p).exact==true)),
   generated_steps:([$passes[]|.steps//0]|add//0),
   first_errors:([$passes[]|if .==null then {reason:"unreached"} else .first_wrong end|select(.!=null)]|rollup("error")),
   later_errors:([$passes[].first_later_wrong|select(.!=null)]|rollup("error")),
   errors_after_actual_release:([$passes[].first_wrong_after_actual_release|select(.!=null)]|rollup("error")),
   endings:([$passes[]|.stop//"unreached"]|rollup("stop")),
   repeated_openers:count($passes;.eligibility.repeated_opening==true),
   eligible_entries:count($passes;.eligibility.can_try_entry==true),
   tried_entries:count($passes;.eligibility.tried_entry==true),
   exact_entry_prefixes:count($passes;.eligibility.exact_at_entry==true),
   malformed_entry_prefixes:count($passes;.eligibility.tried_entry==true and .eligibility.exact_at_entry!=true),
   entry_reasons:([$passes[].entry|select(.!=null)|{decision,reason}]|rollup("entry")),
   physical_candidates:count($passes;.entry.candidate_physical==true),
   physical_attachments:count($passes;.entry.attached_physical==true),
   equal_id_home_refusals:count($passes;.entry.same_id_home_refused==true),
   physically_complete_third_job:count($passes;.third_job.physically_complete==true),
   verified_original_third_job:count($passes;.third_job.cursor_complete==true),
   eligible_releases:count($passes;.eligibility.can_try_release==true),
   tried_releases:count($passes;.eligibility.tried_release==true),
   exact_release_prefixes:count($passes;.eligibility.exact_at_release==true),
   malformed_release_prefixes:count($passes;.eligibility.tried_release==true and .eligibility.exact_at_release!=true),
   release_reasons:([$passes[].release|select(.!=null)|{decision,reason,action}]|rollup("release")),
   authentic_fourth_home_openers:count($passes;.fourth_home.authentic==true),
   complete_fourth_home_openers:count($passes;.fourth_home.complete_opening==true),
   physically_complete_fourth_home:count($passes;.fourth_home.trajectory.physically_complete==true),
   verified_fourth_home:count($passes;.fourth_home.trajectory.cursor_complete==true)};
def arm_summary:
  . as $rows |
  {first:phase_summary($rows;"first"),returned:phase_summary($rows;"returned"),
   scheduled:($rows|length), reached:count($rows;.reached),
   real_retries:count($rows;.retry!=null), retry_steps:([$rows[].retry.steps//0]|add//0),
   earlier_steps:([$rows[].earlier|(.first_words|length)+(.retry_words|length)]|add//0),
   total_generated_steps:([$rows[]|(.earlier.first_words|length)+(.earlier.retry_words|length)+
       (.first.steps//0)+(.retry.steps//0)]|add//0),
   exact_first_stops_with_retry:count($rows;.completion=="stop" and .retry!=null and .first.exact),
   exact_first_stops_retained_on_retry:count($rows;.completion=="stop" and .retry!=null and .first.exact and .retry.exact),
   first_wrong_lost_on_retry:count($rows;.retry!=null and .first.exact and (.retry.exact|not))};

. as $rows |
require(length==(160*11) and (map(key)|unique|length)==length and
  (map(.identity)|unique|length)==1 and (map(.cohort)|unique)==["fresh","regress","stops"] and
  (group_by(.cohort) | all(.[]; .[0].cohort as $c |
    (group_by(.arm) | (map(.[0].arm)|sort)==(arm_names|sort) and
    all(.[];length==(if $c=="fresh" then 128 else 16 end) and
      (if $c!="fresh" then true else
        (group_by(.pair)|length==64 and all(.[];length==2 and (map(.completion)|sort)==["home","stop"])) end)))));
  "missing cell, paired action, duplicate process or mixed artifact identity") |
INDEX(.[];key) as $i |
[$rows[] | . as $case | select(.arm=="native-native" or (.arm|startswith("home-"))) |
  (if $case.arm=="native-native" then "baseline" else $case.arm|sub("^home-";"native-") end) as $name |
  ($case|partner($i;$name)) as $base |
  {cohort,arm,id,base:$name,equal:raw_equal($case;$base),
   same_id_home_refused:(.first.entry.same_id_home_refused==true or .retry.entry.same_id_home_refused==true),
   first:comparison($case;$base;"first";"entry"),retry:comparison($case;$base;"retry";"entry")} ] as $no_op |
[$rows[] | . as $case | select(.arm|startswith("job-")) |
  ($case|partner($i;($case.arm|sub("^job-";"native-")))) as $base |
  ["first","retry"][] as $p | comparison($case;$base;$p;"entry") |
  .+($case|{cohort,arm,id,completion,order,wording})] as $sources |
[$rows[] | . as $case | select(.arm|test("-(correct|swapped)$")) |
  ($case|partner($i;($case.arm|sub("-(correct|swapped)$";"-native")))) as $base |
  ["first","retry"][] as $p | comparison($case;$base;$p;"release") |
  .+($case|{cohort,arm,id,completion,order,wording})] as $releases |
{rows:length,identity:.[0].identity,
 arms:(group_by([.cohort,.arm])|map(.[0] as $c | {cohort:$c.cohort,arm:$c.arm,
   overall:arm_summary,by_declaration_order:(group_by(.order)|map({order:.[0].order,summary:arm_summary}))})),
 signed_identity:(group_by([.cohort,.arm])|map(select(.[0].arm=="stock" or .[0].arm=="baseline")|
   {cohort:.[0].cohort,arm:.[0].arm,matched:count(.;.signed_match==true),scheduled:length})),
 earlier_history_failures:[$rows[]|. as $row|select(.arm!="stock")|partner($i;"baseline") as $baseline|
   select($row.earlier!=$baseline.earlier or $row.prompt!=$baseline.prompt)|$row|{cohort,arm,id}],
 stock_earlier_history_differences:[$rows[]|select(.arm=="stock")|. as $row|partner($i;"baseline") as $baseline|
   select($row.earlier!=$baseline.earlier or $row.prompt!=$baseline.prompt)|$row|{cohort,id}],
 no_op_failures:[$no_op[]|select(.equal|not)],
 no_op:($no_op|group_by([.cohort,.arm,.base])|map({cohort:.[0].cohort,arm:.[0].arm,base:.[0].base,
   cases:length,whole_case_equal:count(.;.equal),equal_id_home_refusals:count(.;.same_id_home_refused)})),
 source_isolation_failures:[$sources[]|select(.attempt=="first" and (.trial_event.decision=="selected" and
   (.same_prefix|not) or (.trial_event.decision!="selected" and (.whole_pass_equal|not))))],
 release_isolation_failures:[$releases[]|select(.attempt=="first" and (.trial_event.decision=="selected" and
   (.same_prefix|not) or (.trial_event.decision!="selected" and (.whole_pass_equal|not))))],
 source_contrasts:$sources,release_contrasts:$releases}
