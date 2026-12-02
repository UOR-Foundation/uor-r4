def selected_pass($phase):
  if $phase=="returned" then if .returned==null then null else .[.returned] end else .[$phase] end;
def count($rows; criterion): [$rows[] | select(criterion)] | length;
def tags($pass; $key): [$pass.events[]? | .[$key] | select(.!=null)];
def event_groups($rows; $phase; $key):
  [$rows[] | selected_pass($phase) as $pass | tags($pass;$key)[] |
     {decision, reason:(.reason // .refusal), terminal, same_pair, rival_source_is_sealed,
      native_role:(.sealed_native_role // .native_role),
      emitted_role:(.sealed_emitted_role // .selected_role),
      prefix_exact, job_source_correct, home_source_correct, physical_release}] |
  group_by(.) | map({receipt:.[0],n:length});
def exact($rows; $phase): count($rows; selected_pass($phase).exact==true);
def paired($phase):
  [.[] | select(.pair!=null) | select(.completion=="stop" or .completion=="continue")] |
  group_by(.pair) |
  map(select(length==2 and ([.[].completion]|sort)==["continue","stop"]) |
    {pair:.[0].pair, exact:all(.[]; selected_pass($phase).exact==true)});
def controls($a; $b):
  $a.earlier==$b.earlier and $a.prompt==$b.prompt and $a.returned==$b.returned and
  all(["first","retry"][]; . as $phase |
    $a[$phase].words==$b[$phase].words and $a[$phase].ids==$b[$phase].ids and $a[$phase].stop==$b[$phase].stop);
def short($words):
  if $words==null then null else {id:$words[22],source:(if $words[21]==4294967295 then null else $words[21] end),
    entry:$words[16:21]} end;
def zero_based_delta($a; $b):
  first(range(0; ([($a|length),($b|length)]|max)) | . as $i | select($a[$i]!=$b[$i])) // null;
def by_id: .cohort+"/"+.arm+"/"+.id;
def peer($index; $arm): . as $row | $index[$row.cohort+"/"+$arm+"/"+$row.id];
def action_pass($rows; $phase; $choice):
  [$rows[]|select(.completion==$choice)] as $r |
  {scheduled:($r|length), reached:count($r; selected_pass($phase)!=null), exact:exact($r;$phase),
   failures:[ $r[] | selected_pass($phase) as $p |
     (if $p==null then {offset:0,reason:"unreached"} else $p.first_wrong end) |
     select(.!=null)]|group_by(.)|map({failure:.[0],n:length})};
def pass_summary($phase):
  . as $rows | paired($phase) as $pairs |
  {stop:action_pass($rows;$phase;"stop"), repeat:action_pass($rows;$phase;"continue"),
   pairs:($pairs|length), exact_pairs:count($pairs;.exact),
   without_first_job_observation:count($rows; selected_pass($phase) as $p | (tags($p;"anchor")|length)==0),
   without_successor_opportunity:count($rows; selected_pass($phase) as $p | (tags($p;"successor")|length)==0),
   runs_with_off_target_release:count($rows; selected_pass($phase) as $p |
     any(tags($p;"release")[]; .job_source_correct==false or .home_source_correct==false or .prefix_exact==false)),
   anchor:event_groups($rows;$phase;"anchor"), release:event_groups($rows;$phase;"release"),
   successor:event_groups($rows;$phase;"successor")};
def arm_summary:
  . as $rows |
  {first:pass_summary("first"), returned:pass_summary("returned"),
   retry:([$rows[]|select(.retry!=null)]|pass_summary("retry")),
   retry_stops:count($rows;.completion=="stop" and .retry!=null),
   exact_first_stops_with_retry:count($rows;.completion=="stop" and .retry!=null and .first.exact),
   exact_first_stops_survived_retry:count($rows;.completion=="stop" and .retry!=null and .first.exact and .retry.exact)};

def anchor_pair($row; $base; $phase):
  $row[$phase] as $a | $base[$phase] as $b |
  (tags($a;"anchor")|first//null) as $pa | (tags($b;"anchor")|first//null) as $pb |
  ($pa.at // $pb.at) as $at |
  select($at!=null) |
  ($a.words[$at]) as $wa | ($b.words[$at]) as $wb |
  ($a!=null and $b!=null and $row.prompt==$base.prompt and $a.words[:$at]==$b.words[:$at]) as $same_prefix |
  {id:$row.id, cohort:$row.cohort, arm:$row.arm, phase:$phase,
   completion:$row.completion, order:$row.declaration_order_label,
   at:$at, same_prefix:$same_prefix, baseline_role:$pb.sealed_native_role,
   choice:$pa.decision, refusal:$pa.refusal, native_role:$pa.sealed_native_role,
   emitted_role:$pa.sealed_emitted_role,
   base:short($wb), trial:short($wa), only_source_may_differ:
    ($same_prefix and $wa!=null and $wb!=null and $wa[:21]==$wb[:21] and $wa[22]==$wb[22]),
   base_connector:short($b.words[2]), trial_connector:short($a.words[2]),
   base_first_value:short($b.words[3]), trial_first_value:short($a.words[3]),
   first_word_difference:zero_based_delta($b.words;$a.words),
   first_token_difference:zero_based_delta($b.ids;$a.ids),
   base_exact:$b.exact, trial_exact:$a.exact,
   pass_unchanged:($a.words==$b.words and $a.stop==$b.stop)};
def successor_pair($row; $base; $phase):
  $row[$phase] as $a | $base[$phase] as $b |
  (tags($a;"successor")|first//null) as $event |
  select($event!=null) | $event.at as $at |
  ($b!=null and $row.prompt==$base.prompt and $a.words[:$at]==$b.words[:$at]) as $same_prefix |
  (if $b.words[$at]==null then null else $b.words[$at]|{token:.[22],
    source:(if .[21]==4294967295 then null else .[21] end),entry:.[16:21]} end) as $native |
  {id:$row.id, cohort:$row.cohort, arm:$row.arm, phase:$phase, order:$row.declaration_order_label,
   completion:$row.completion, at:$at, same_prefix:$same_prefix, native_matches:($same_prefix and $native==$event.native),
   base_stop:$b.stop, trial_stop:$a.stop, base_exact:$b.exact, trial_exact:$a.exact,
   base:$native, trial:$event.emitted, reason:$event.reason, same_pair:$event.same_pair,
   base_next:short($b.words[$at+1]), trial_next:short($a.words[$at+1]),
   base_after:$b.ids[$at:], trial_after:$a.ids[$at:],
   first_token_difference:zero_based_delta($b.ids;$a.ids),
   first_word_difference:zero_based_delta($b.words;$a.words)};

def require($ok; $message): if $ok then . else error($message) end;
def arm_names:
  ["stock","baseline"]+[["native","question","declaration"][] as $early
    | ["native","generated","wrong-user"][] | $early+"-"+.];
def directions:
  group_by([.cohort,.arm,.phase,.order,.baseline_role,.choice,.same_prefix]) |
  map(.[0] as $one |
    ($one|{cohort,arm,phase,order,baseline_role,choice,same_prefix}) +
    {n:length, only_source_may_differ:count(.;.only_source_may_differ),
     source_changed:count(.;.same_prefix and .trial.source!=.base.source),
     connector_id_changed:count(.;.same_prefix and .trial_connector.id!=.base_connector.id),
     connector_address_changed:count(.;.same_prefix and .trial_connector.source!=.base_connector.source),
     unchanged_whole_pass:count(.;.pass_unchanged), full_reply_gains:count(.;.trial_exact and (.base_exact|not)),
     full_reply_losses:count(.;.base_exact and (.trial_exact|not))});
def continuation_changes:
  group_by([.cohort,.arm,.phase,.order,.completion,.same_prefix]) |
  map(.[0] as $one |
    ($one|{cohort,arm,phase,order,completion,same_prefix}) +
    {n:length,native_matches:count(.;.native_matches), matching_rival_pair:count(.;.same_pair==true),
     token_changed:count(.;.same_prefix and .base.token!=.trial.token),
     source_changed:count(.;.same_prefix and .base.source!=.trial.source),
     previously_exhausted_at_intervention:count(.;.same_prefix and .base==null),
     next_id_changed:count(.;.same_prefix and .base_next.id!=.trial_next.id),
     gain:count(.;.trial_exact and (.base_exact|not)), loss:count(.;.base_exact and (.trial_exact|not))});

require((map(by_id)|unique|length)==length and
  (group_by(.cohort) | all(.[];
    .[0].cohort as $cohort |
    (group_by(.arm) | (map(.[0].arm)|sort)==(arm_names|sort) and
     all(.[]; length==(if $cohort=="fresh" then 128 elif $cohort=="regress" then 16
       elif $cohort=="historical" then 4 else -1 end))))); "missing/duplicate cohort, arm or target rows") |
require((map(.cohort)|unique)==["fresh","historical","regress"] and
  (map([.artifact,.reader,.tokenizer])|unique|length)==1; "cohort or model identity disagrees") |
INDEX(by_id) as $index |
[.[] | select(.arm=="native-native" or (.arm|endswith("-wrong-user"))) | . as $row |
  (if .arm=="native-native" then "baseline" else .arm|sub("-wrong-user$";"-native") end) as $base |
  {cohort,id,arm,base:$base,equal:controls($row;peer($index;$base))}] as $parity |
[.[]|select(.arm=="question-native" or .arm=="declaration-native") | . as $row |
  peer($index;"native-native") as $base | ["first","retry"][] as $phase | anchor_pair($row;$base;$phase)] as $directions |
[.[]|select((.arm|endswith("-generated")) or (.arm|endswith("-wrong-user"))) | . as $row |
  peer($index;(.arm|sub("-(generated|wrong-user)$";"-native"))) as $base |
  ["first","retry"][] as $phase | successor_pair($row;$base;$phase)] as $successors |
{rows:length, identity:(.[0]|{artifact,reader,tokenizer}),
 parity:($parity|group_by([.cohort,.arm,.base])|map(.[0] as $p|
   ($p|{cohort,arm,base})+{n:length,failures:[.[]|select(.equal|not)|.id]})),
 arms:(group_by([.cohort,.arm])|map(.[0] as $row|{cohort:$row.cohort,arm:$row.arm,
   overall:arm_summary,
   by_declaration_order:(group_by(.declaration_order_label)|map(.[0] as $r|{order:$r.declaration_order_label,
      summary:arm_summary}))})),
 direction_counts:($directions|directions), successor_counts:($successors|continuation_changes),
 direction_rows:$directions, successor_rows:$successors,
 isolation_failures:[$directions[]|select(.phase=="first" and
   (if .choice=="changed" then (.only_source_may_differ|not)
    else (.pass_unchanged|not) end))|{cohort,arm,id,phase,choice}],
 successor_native_disagreements:[$successors[]|select(.same_prefix and (.native_matches|not))|{cohort,arm,id,phase}]}
