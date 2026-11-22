def count(stream): [stream] | length;
def frequency: group_by(.) | map({value:.[0],n:length});
def pass_counts:
  . as $passes |
  {exact:count($passes[] | select(.exact)),
   eos:count($passes[] | select(.terminal=="eos")),
   content_exact:count($passes[] | select(.content_exact)),
   terminal:([$passes[].terminal]|frequency),
   has_target:count($passes[]|select(.target!=null)),
   no_wrong:count($passes[]|select(.first_wrong==null)),
   first_wrong:([$passes[].first_wrong | select(.!=null)|{index,expected,actual,
     source:.decision.step.source,source_role:.decision.source_role}]|frequency),
   retry_causes:([$passes[].retry_cause | if .==null then null else {index,form,resolution,failure:.dependency.failure,action:.decision.action} end]|frequency),
   resolution:([$passes[]|if .job_copy==null then null else
     {addresses:[.job_copy.reads[].source],release:.job_copy.release.source,
      incoming:(.job_copy.next_lookup.incoming_cursor//.job_copy.next_exhaustion.incoming_cursor),
      lookup_cursor:(.job_copy.next_lookup.lookup_cursor//.job_copy.next_exhaustion.lookup_cursor),
      actual_source:.job_copy.next_lookup.source,actual_token:.job_copy.next_lookup.emitted,
      exhaustion:(.job_copy.next_exhaustion!=null), role:.next_release.source_role} end]|frequency)};
def endpoints:
  . as $rows |
  reduce ["advance","persistent"][] as $arm ({};
    .[$arm] = {rows:($rows|length),
      first:([$rows[] | .[$arm][0]]|pass_counts),
      retained:([$rows[] | .[$arm][-1]]|pass_counts),
      discarded:([$rows[]|.[$arm][]|select(.discarded)]|pass_counts),
      additional_attempts:([$rows[]|.[$arm][1:][]]|pass_counts),
      gained_first:count($rows[]|select(.advance[0].exact==false and .[$arm][0].exact)),
      lost_first:count($rows[]|select(.advance[0].exact and .[$arm][0].exact==false)),
      gained_retained:count($rows[]|select(.advance[-1].exact==false and .[$arm][-1].exact)),
      lost_retained:count($rows[]|select(.advance[-1].exact and .[$arm][-1].exact==false))});
def pairs:
  group_by(.pair) as $pairs |
  if all($pairs[]; length==2 and ([.[].intent]|sort)==["continue","stop"]) then . else error("intent pair coverage") end |
  reduce ["advance","persistent"][] as $arm ({};
    .[$arm] = {pairs:($pairs|length),first_eos_both:count($pairs[] | select(all(.[]; .[$arm][0].terminal=="eos"))),
      retained_eos_both:count($pairs[] | select(all(.[]; .[$arm][-1].terminal=="eos"))),
      first_exact_both:count($pairs[] | select(all(.[]; .[$arm][0].exact))),
      retained_exact_both:count($pairs[] | select(all(.[]; .[$arm][-1].exact)))});
def grouped:
  {all:endpoints, pairs:pairs,
   by_ending:(group_by(.ending)|map({ending:.[0].ending,arms:endpoints,pairs:pairs})),
   by_intent_and_ending:(group_by([.intent,.ending])|map({intent:.[0].intent,ending:.[0].ending,arms:endpoints}))};
.[0] as $nothing | .[1] as $home |
if ($nothing|map(.id)|sort)==($home|map(.id)|sort) then . else error("fixed state coverage") end |
([$nothing[] | select(.intent=="stop")]+[$home[] | select(.intent=="continue")]) as $matched |
([$nothing[] | select(.intent=="continue")]+[$home[] | select(.intent=="stop")]) as $crossed |
{fixed_nothing:($nothing|grouped),fixed_home:($home|grouped),matched:($matched|grouped),crossed:($crossed|grouped)}
