def count($rows; test): [$rows[] | select(test)] | length;
def require($condition; $message): if $condition then . else error($message) end;
def exact_pair($rows; $key):
  [$rows[] | select(.[$key]!=null)] | group_by(.[$key]) |
  map(select(length==2)) as $groups |
  {issued:($groups|length),
   before:count($groups; all(.[]; .before.returned.exact==true)),
   after:count($groups; all(.[]; .after.returned.exact==true)),
   both:count($groups; all(.[]; .before.returned.exact==true and .after.returned.exact==true)),
   gained:count($groups; all(.[]; .after.returned.exact==true) and any(.[]; .before.returned.exact!=true)),
   lost:count($groups; all(.[]; .before.returned.exact==true) and any(.[]; .after.returned.exact!=true))};
def verified_target($attempt):
  .[$attempt].decision.eligible==true and .[$attempt].decision.verified_period==true;
def matched_phase($rows; $attempt):
  [$rows[] | select((.before|verified_target($attempt)) and (.after|verified_target($attempt)))] as $common |
  {both_authenticated:($common|length),
   before_correct:count($common; .before[$attempt].decision.chose==.completion),
   after_correct:count($common; .after[$attempt].decision.chose==.completion),
   by_horizon_pair:(
      [$common[] | select(.pair!=null)] | group_by(.pair) | map(select(length==2)) as $pairs |
      {both_authenticated:($pairs|length),
       before_correct:count($pairs; all(.[]; .before[$attempt].decision.chose==.completion)),
       after_correct:count($pairs; all(.[]; .after[$attempt].decision.chose==.completion))})};
def same_anchor($a; $b):
  ($a.earlier|del(.mode,.first_steps,.retry_steps))==($b.earlier|del(.mode,.first_steps,.retry_steps));
def later_payload($row): {prompt:$row.prompt,ids:$row.returned.ids,stop:$row.returned.stop,text:$row.visible_text};
def row($a; $b):
  require([$a.id,$a.cohort,$a.target,$a.pair,$a.role_pair,$a.admission_pair,$a.expected_admission] ==
    [$b.id,$b.cohort,$b.target,$b.pair,$b.role_pair,$b.admission_pair,$b.expected_admission];
    "incompatible rows in pairwise grade") |
  {id:$a.id,pair:$a.pair,role_pair:$a.role_pair,admission_pair:$a.admission_pair,
   kind:$a.kind,family:$a.family,completion:$a.completion,
   expected_admission:$a.expected_admission,target_length:($a.target|length),
   same_anchor:same_anchor($a;$b),both_reached:($a.reached and $b.reached),
   same_later:($a.reached and $b.reached and later_payload($a)==later_payload($b)),
   before:($a|{admission,routing,reached,later_mode,retry,unreached_error,
     first:(.first|del(.units,.final_read)),returned:(.returned|del(.units,.final_read))}),
   after:($b|{admission,routing,reached,later_mode,retry,unreached_error,
     first:(.first|del(.units,.final_read)),returned:(.returned|del(.units,.final_read))})};
def attempts($rows; $attempt):
  {before:count($rows; .before[$attempt].exact==true),
   after:count($rows; .after[$attempt].exact==true),
   gained:count($rows; .before[$attempt].exact!=true and .after[$attempt].exact==true),
   lost:count($rows; .before[$attempt].exact==true and .after[$attempt].exact!=true),
   first_role_gained:count($rows; .before[$attempt].first_role_correct!=true and .after[$attempt].first_role_correct==true),
   first_role_lost:count($rows; .before[$attempt].first_role_correct==true and .after[$attempt].first_role_correct!=true),
   authenticated_before:count($rows; .before[$attempt].exact_authenticated==true),
   authenticated_after:count($rows; .after[$attempt].exact_authenticated==true),
   matched_release:matched_phase($rows;$attempt)};
def summary($rows):
  {rows:($rows|length),both_reached:count($rows; .both_reached),
   same_genuine_history:count($rows; .same_anchor),
   same_returned:count($rows; .same_anchor and .same_later),
   first:attempts($rows;"first"),returned:attempts($rows;"returned"),
   exact_horizon_pairs:exact_pair($rows;"pair"),exact_role_pairs:exact_pair($rows;"role_pair"),
   fallbacks:{expected:count($rows; .expected_admission=="defer"),
    zero_token_explicit:count($rows; .expected_admission=="defer" and .after.admission.explicit_zero_token_defer),
    pre_output_deferral:count($rows; .expected_admission=="defer" and .after.admission.pre_output_deferral),
    genuine_stock_payload_match:count($rows; .expected_admission=="defer" and .same_anchor and .same_later),
    pre_output_and_same_as_stock:count($rows; .expected_admission=="defer" and .after.admission.pre_output_deferral and
      .same_anchor and .same_later),
    explicit_and_same_as_stock:count($rows; .expected_admission=="defer" and .after.admission.explicit_zero_token_defer and
      .same_anchor and .same_later)}};

INDEX($before[0][];.id) as $old |
INDEX($after[0][];.id) as $new |
require(($old|keys)==($new|keys) and ($old|length)==($before[0]|length) and
  ($new|length)==($after[0]|length); "cohort enrollment mismatch") |
[$after[0][] | .id as $id | row($old[$id];$new[$id])] as $rows |
{summary:summary($rows),
 must_take:summary([$rows[] | select(.expected_admission=="take")]),
 must_defer:summary([$rows[] | select(.expected_admission=="defer")]),
 by_kind:($rows|group_by(.kind)|map({kind:.[0].kind,summary:summary(.)})),rows:$rows}
