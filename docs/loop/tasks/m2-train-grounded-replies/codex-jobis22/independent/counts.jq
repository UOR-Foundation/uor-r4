def count(stream): [stream] | length;
def frequency: group_by(.) | map({value:.[0],n:length});
def endpoints:
  . as $rows |
  reduce ["native","successor","literal"][] as $arm ({};
    .[$arm] = {
      rows:($rows|length),
      first_exact:count($rows[] | select(.[$arm][0].exact)),
      retained_exact:count($rows[] | select(.[$arm][-1].exact)),
      first_eos:count($rows[] | select(.[$arm][0].terminal=="eos")),
      retained_eos:count($rows[] | select(.[$arm][-1].terminal=="eos")),
      first_content_exact:count($rows[] | select(.[$arm][0].content_exact)),
      retained_content_exact:count($rows[] | select(.[$arm][-1].content_exact)),
      paired_eos:count($rows[] | select(.native[-1].terminal=="eos" and .[$arm][-1].terminal=="eos")),
      gained_exact:count($rows[] | select((.native[-1].exact|not) and .[$arm][-1].exact)),
      lost_exact:count($rows[] | select(.native[-1].exact and (.[$arm][-1].exact|not))),
      passes:count($rows[] | .[$arm][]),
      more_passes_than_native:count($rows[] | select((.[$arm]|length)>(.native|length))),
      fewer_passes_than_native:count($rows[] | select((.[$arm]|length)<(.native|length))),
      discarded_passes:count($rows[] | .[$arm][] | select(.discarded)),
      target_alignment:([$rows[] | .[$arm][] | select(.boundary.observed_index!=null) |
        [.boundary.observed_index==.boundary.reference_index,.boundary.successor_is_expected]] | frequency),
      target_outcomes:([$rows[] | .[$arm][] | .boundary.outcome] | frequency),
      next_address_roles:([$rows[] | .[$arm][] | [.next.incoming.role,.next.lookup.role,.next.emitted_source.role]] | frequency),
      first_value_correct:count($rows[] | select(.[$arm][0].next.matches_expected)),
      retained_value_correct:count($rows[] | select(.[$arm][-1].next.matches_expected)),
      first_value_from_first_job:count($rows[] | select(.[$arm][0].next.from_first_job_value)),
      retained_value_from_first_job:count($rows[] | select(.[$arm][-1].next.from_first_job_value)),
      first_value_addresses:([$rows[] | .[$arm][0].next |
        [.incoming.role,.lookup.role,.emitted_source.role]] | frequency),
      retained_value_addresses:([$rows[] | .[$arm][-1].next |
        [.incoming.role,.lookup.role,.emitted_source.role]] | frequency),
      first_wrong_token_pairs:([$rows[] | .[$arm][0].first_wrong | select(.!=null) |
        [.expected,.decision.token,.decision.emitted_source.role]] | frequency),
      retained_wrong_token_pairs:([$rows[] | .[$arm][-1].first_wrong | select(.!=null) |
        [.expected,.decision.token,.decision.emitted_source.role]] | frequency),
      terminal_outcomes:([$rows[] | .[$arm][-1].terminal] | frequency)
    });
def both_states($n; $h):
  ($h|INDEX(.id)) as $by_id |
  reduce ["native","successor","literal"][] as $arm ({};
    .[$arm] = {
      first_eos_in_both:count($n[] | select(.[$arm][0].terminal=="eos" and $by_id[.id][$arm][0].terminal=="eos")),
      retained_eos_in_both:count($n[] | select(.[$arm][-1].terminal=="eos" and $by_id[.id][$arm][-1].terminal=="eos")),
      retained_same_reply:count($n[] | select(.[$arm][-1].reply==$by_id[.id][$arm][-1].reply))
    });
.[0] as $nothing | .[1] as $home |
([$nothing[] | select(.intent=="stop")]+[$home[] | select(.intent=="continue")]) as $matched |
([$nothing[] | select(.intent=="continue")]+[$home[] | select(.intent=="stop")]) as $unmatched |
{fixed_nothing:($nothing|endpoints),fixed_home:($home|endpoints),
 fixed_state_pairs:both_states($nothing;$home),
 matched:($matched|endpoints),unmatched:($unmatched|endpoints),
 matched_by_intent_and_ending:($matched | group_by([.intent,.ending]) |
   map({intent:.[0].intent,ending:.[0].ending,arms:endpoints})),
 matched_intent_pairs:($matched | group_by(.pair) as $pairs |
   if all($pairs[]; length==2 and ([.[].intent]|sort)==["continue","stop"]) then . else error("expected one stop and one continue row for each scenario") end |
   reduce ["native","successor","literal"][] as $arm ({};
     .[$arm] = {pairs:($pairs|length),first_eos_both:count($pairs[] | select(all(.[]; .[$arm][0].terminal=="eos"))),
       retained_eos_both:count($pairs[] | select(all(.[]; .[$arm][-1].terminal=="eos"))),
       first_exact_both:count($pairs[] | select(all(.[]; .[$arm][0].exact))),
       retained_exact_both:count($pairs[] | select(all(.[]; .[$arm][-1].exact)))}))}
