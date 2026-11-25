def count(test): map(select(test)) | length;
def index: INDEX(.[];.id);
def pair_count(key; test):
  map(select(.[key]!=null)) | group_by(.[key]) |
  map(select(length==2)) |
  {issued:length, exact:count(all(.[];test))};
def totals:
  {issued:length, reached:count(.reached), targets:count(.target),
   raw_exact:count(.returned.exact), first_exact:count(.first.exact), visible_exact:count(.visible),
   authenticated:count(.returned.auth), fourth:count(.returned.fourth),
   verified_third:count(.returned.verified_third), same_id_wrong_address:count(.returned.rival),
   correct_after_verified_third:count(.returned.verified_third and .returned.decision==.completion),
   release_pair:pair_count("pair";.returned.verified_third and .returned.decision==.completion),
   first_role_correct:count(.returned.first_role), retries:count(.retry),
   took_over:count(.take), explicit:count(.explicit), no_match:count(.no_match),
   without_source:count(.no_source), exact_stock_payload:count(.stock_payload),
   pre_output_exact_stock:count(.reject and .stock_payload),
   errors:(map(.returned.error//.unreached) | map(select(.!=null)) |
     group_by([.offset,.expected,.actual,.reason]) | map(.[0]+{count:length}) | sort_by(-.count,.offset)),
   first_errors:(map(.first.error//.unreached) | map(select(.!=null)) |
     group_by([.offset,.expected,.actual,.reason]) | map(.[0]+{count:length}) | sort_by(-.count,.offset)),
   horizon_raw:pair_count("pair";.returned.exact), horizon_auth:pair_count("pair";.returned.auth),
   role_raw:pair_count("role_pair";.returned.exact), role_auth:pair_count("role_pair";.returned.auth)};
def transition($key; test):
  {before:count(.[$key][0]|test),after:count(.[$key][1]|test),
   gained:count((.[$key][0]|test|not) and (.[$key][1]|test)),
   lost:count((.[$key][0]|test) and (.[$key][1]|test|not))};
def slim:
  {id,reached,take,selected,explicit,no_match,reject,role_steps,retry,visible,stock_payload,
   first_error:(.returned.error//.unreached),exact:(.returned.exact==true),auth:(.returned.auth==true)};
def causal_pair:
  (map(select(.label=="take"))|.[0]) as $p |
  (map(select(.label=="defer"))|.[0]) as $n |
  if length!=2 or $p==null or $n==null then error("bad admission pair labels")
  else {pair:$p.admission_pair, family:$p.family, positive:$p.id, negative:$n.id,
    credit:([range(0;4) as $j |
      ($p.arms[$j]|.take and .returned.auth) and
      ($n.arms[$j]|.reached and (.take|not) and .role_steps==0 and .stock_payload)]),
    explicit:($n.arms[3].explicit), learned:($n.arms[3].reject),
    on_votes:([ $p.arms[3].selected, $n.arms[3].selected ])} end;
def transition_row($old; $new): {ab:[$old,$new]};
def canonical_values:
  {reached,visible:(.visible_exact==true),take:.admission.took_over,
   explicit:.admission.explicit_zero_token_defer, reject:.admission.pre_output_deferral,
   retry, error:(.returned.first_error//.unreached_error), first_error:(.first.first_error//.unreached_error),
   exact:(.returned.exact==true), first_exact:(.first.exact==true),
   auth:(.returned.exact_authenticated==true), first_auth:(.first.exact_authenticated==true),
   verified_third:(.returned.decision.verified_period==true),
   first_verified_third:(.first.decision.verified_period==true)};
def independent_values:
  {reached,visible,take,explicit,reject,retry,error:(.returned.error//.unreached),
   first_error:(.first.error//.unreached), exact:(.returned.exact==true),first_exact:(.first.exact==true),
   auth:(.returned.auth==true),first_auth:(.first.auth==true),verified_third:(.returned.verified_third==true),
   first_verified_third:(.first.verified_third==true)};

["stock","original","legacy","legacy-admit"] as $labels |
[$stock[0],$original[0],$legacy[0],$admit[0]] as $arm_lists |
[$arm_lists[]|index] as $arms |
[$stock_grade[0],$original_grade[0],$legacy_grade[0],$admit_grade[0]]|map(index) as $grades |
($arms[0]|keys) as $ids |
if all($arms[], $grades[];keys==$ids) then . else error("arm and canonical enrollments differ") end |
[$ids[] as $id | $arms[0][$id] as $s |
  {id:$id,label:$s.label,kind:$s.kind,family:$s.family,admission_pair:$s.admission_pair,
   arms:[$arms[][$id] | .stock_payload=(.reached and $s.reached and .early==$s.early and .later==$s.later)]}] as $rows |
($rows | map(select(.admission_pair!=null)) | group_by(.admission_pair) | map(causal_pair)) as $pairs |
{issued:($rows|length),
 arms:[range(0;4) as $i | ($rows | map(.arms[$i])) as $table |
   {name:$labels[$i],overall:($table|totals),
    label_subsets:($table|group_by(.label)|map({class:.[0].label,summary:totals})),
    completion_subsets:($table|map(select(.completion!=null))|group_by(.completion)|
      map({completion:.[0].completion,summary:totals})),
    subsets:($table|group_by(.kind)|map({kind:.[0].kind,summary:totals})),
    canonical_disagreements:[$table[]|. as $raw | $grades[$i][.id] as $grade |
      ($raw|independent_values) as $a | ($grade|canonical_values) as $b |
      select($a!=$b) | {id:$raw.id,differing_fields:[$a|keys[]|select($a[.]!=$b[.])]}]}],
 original_padded_same_payload:($rows|count(.arms[1].early==.arms[2].early and .arms[1].later==.arms[2].later)),
 original_padded_same_grades:($rows|count((.arms[1]|independent_values)==(.arms[2]|independent_values))),
 original_padded_same_steps:($rows|count(.arms[1].role_steps==.arms[2].role_steps)),
 direct:($rows | group_by(.label) | map({class:.[0].label,rows:length,
   reach:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.reached)),
   take:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.take)),
   visible:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.visible)),
   raw_exact:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.returned.exact==true)),
   auth:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.returned.auth==true)),
   signed_stock_payload:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.stock_payload)),
   pre_output_explicit:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.explicit)),
   pre_output_no_match:(map(transition_row(.arms[2];.arms[3]))|transition("ab";.no_match))})),
 scope_pairs:{issued:($pairs|length),off:($pairs|count(.credit[2])),on:($pairs|count(.credit[3])),
  gained:($pairs|count(.credit[3] and (.credit[2]|not))),lost:($pairs|count(.credit[2] and (.credit[3]|not))),
  on_explicit:($pairs|count(.credit[3] and .explicit)),on_no_match:($pairs|count(.credit[3] and .learned and (.explicit|not))),
  rows:$pairs},
 case_changes:[$rows[] | select((.arms[2]|independent_values)!=(.arms[3]|independent_values)) |
   {id,label,kind,family,admission_pair,off:(.arms[2]|slim),on:(.arms[3]|slim)}]}
