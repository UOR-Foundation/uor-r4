# Released 4392 TRAIN fixture only. Grouping bounds are empirical on this roster.
def need($ok; $why): if $ok then . else error($why) end;
def tokens_at($prefix; $range):
  $range as [$start,$end] |
  need(($range|length)==2 and ($start|type)=="number" and ($end|type)=="number"
       and ($start|floor)==$start and ($end|floor)==$end
       and 0<$start and $start<$end and $end<=($prefix|length);
       "bad original token range") |
  $prefix[$start:$end];

def row:
  . as $r |
  [$r.mentions[] | select(.entity==$r.focal_entity)] as $focal |
  need(($focal|length)==1 and ([$r.mentions[] | select(.entity==$r.rival_entity)]|length)==1
       and ($r.mentions|length)==2 and ($r.prefix|length)>=10;
       "unexpected focal or rival occurrence roster") |
  $focal[0] as $focus |
  [$r.facts[] | select(.entity==$focus.entity and .fact==$focus.fact)] as $focal_facts |
  need(($focal_facts|length)>=1 and ($focal_facts|length)<=2
       and all($focal_facts[]; .assertion as $truth |
         ["direct","denied","unendorsed_quote","missing","corrected"] | index($truth)!=null);
       "unknown focal assertion") |
  [$focal_facts[] | select(.assertion=="direct")] as $direct |
  need(([$direct[].value]|unique|length)==($direct|length);
       "duplicate direct focal fact") |
  ($focus.role=="requested") as $role |
  (($direct|length)==1) as $fact |
  (if $role and $fact then
     $direct[0] | {entity,fact,value,tokens:.value_span.tokens} as $s |
     need(($s.tokens|type)=="array"; "eligible fact lacks exact value") | [$s]
   else [] end) as $source |
  need($source==$r.eligible_sources; "independent focal policy disagrees with complete detached gold source") |
  (if ($source|length)==0 then [] else tokens_at($r.prefix; $source[0].tokens) end) as $output |
  {
    category:$r.category,
    role_only:$role,
    fact_only:$fact,
    role_and_fact:($role and $fact),
    answerable:($source|length)>0,
    original_answer_ids:$output,
    # A known focal entity is an oracle premise in these signatures.
    role_signature: [$focus.entity, $focus.fact, $focus.role],
    fact_signature: [$focus.entity, $focus.fact,
      ($focal_facts | map({assertion,value}) | sort_by(.assertion,.value))],
    tail_10:$r.prefix[-10:]
  };

def confusion($axis):
  {true_positive:map(select(.answerable and .[$axis]))|length,
   false_positive:map(select((.answerable|not) and .[$axis]))|length,
   true_negative:map(select((.answerable|not) and (.[$axis]|not)))|length,
   false_negative:map(select(.answerable and (.[$axis]|not)))|length};

def empirical_ceiling(signature; target):
  group_by(signature) | map({
    rows:length,
    labels:(group_by(target)|map(length)|sort)
  }) as $classes |
  {signatures:($classes|length),
   repeated_signatures:([$classes[]|select(.rows>1)]|length),
   mixed_label_signatures:([$classes[]|select((.labels|length)>1)]|length),
   rows_in_mixed_label_signatures:([$classes[]|select((.labels|length)>1)|.rows]|add // 0),
   max_correct:([$classes[].labels[-1]]|add // 0),
   unavoidable_errors:([$classes[]|.rows-.labels[-1]]|add // 0)};

([.[] | row]) as $rows |
need(($rows|length)==3648 and ([$rows[]|select(.answerable)]|length)==512;
     "unexpected 4392 v3 row denominators") |
{
  schema:"uor-r4.4392-train-information-ceilings/1",
  split:"train",
  grade_sha256:$grade_sha256,
  panel_receipt_sha256:$receipt_sha256,
  rows:($rows|length),
  answerable_rows:([$rows[]|select(.answerable)]|length),
  independent_focal_eligibility_matches_complete_gold_rows:($rows|length),
  oracle_rule_confusion:($rows|{role_only:confusion("role_only"),
    fact_only:confusion("fact_only"),role_and_fact:confusion("role_and_fact")}),
  by_category:($rows|group_by(.category)|map({
    key:.[0].category,value:{rows:length,role_only:confusion("role_only"),
      fact_only:confusion("fact_only"),role_and_fact:confusion("role_and_fact")}
  })|from_entries),
  empirical_max_correct_with_given_information: {
    role_only:($rows|{answerability:empirical_ceiling(.role_signature;.answerable),
      exact_original_answer_ids_or_abstain:empirical_ceiling(.role_signature;.original_answer_ids)}),
    fact_only:($rows|{answerability:empirical_ceiling(.fact_signature;.answerable),
      exact_original_answer_ids_or_abstain:empirical_ceiling(.fact_signature;.original_answer_ids)}),
    role_and_fact:($rows|{answerability:empirical_ceiling([.role_signature,.fact_signature];.answerable),
      exact_original_answer_ids_or_abstain:empirical_ceiling([.role_signature,.fact_signature];.original_answer_ids)}),
    final_10_original_prefix_ids:($rows|{answerability:empirical_ceiling(.tail_10;.answerable),
      exact_original_answer_ids_or_abstain:empirical_ceiling(.tail_10;.original_answer_ids)})
  }
}
