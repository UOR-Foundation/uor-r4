def tally(f): map(select(f)) | length;
def phase($phase):
  {eos:tally(.[$phase].eos),exact:tally(.[$phase].exact),
   count_steps:(map(.[$phase].steps)|add // 0),
   wrong_offsets:(map(.[$phase].first_wrong.offset)|group_by(.)|
     map({offset:.[0],n:length})),
   action_selected:tally(.[$phase].decision.action.decision=="selected"),
   action_target_match:tally(.[$phase].decision.action_matches_reference),
   action_abstained:tally(.[$phase].decision.action.decision=="abstained"),
   opener_emitted_from_first_job:tally(.[$phase].decision as $decision |
      $decision.required_action=="repeat" and $decision.id==$decision.expected and
      $decision.used.address==$decision.generated_job_opening),
   physical_home_prefix:tally(.[$phase].decision.exact_prefix and
      .[$phase].decision.physical_home_prefix),
   exact_boundary_release:tally(.[$phase].decision.exact_prefix and
      .[$phase].decision.release.transition=="released"),
   exact_boundary_next:tally(.[$phase].decision.exact_prefix and
      .[$phase].decision.release.transition=="released" and
      .[$phase].decision.id==.[$phase].decision.expected)};
def stop_survival:
  map(select(.completion=="stop")) as $stops |
  ($stops|map(select(.retry))) as $retries |
  {all:($stops|length), first_exact:($stops|tally(.first.exact)),
   returned_exact:($stops|tally(.returned.exact)),
   retry:($retries|length), retry_first_exact:($retries|tally(.first.exact)),
   retry_kept:($retries|tally(.first.exact and .returned.exact)),
   retry_lost:($retries|tally(.first.exact and (.returned.exact|not))),
   retry_new:($retries|tally((.first.exact|not) and .returned.exact)),
   exact_without_retry:($stops|tally((.retry|not) and .first.exact))};
def paired($phase):
  tally((map(.completion)|sort)==["continue","stop"] and
       all(.[];.[$phase].exact) and .[0][$phase].seq!=.[1][$phase].seq);
def other_gold($phase):
  map(select((map(.completion)|sort)==["continue","stop"]) |
    . as $pair | [range(0;2) as $i |
      select($pair[$i][$phase].eos and $pair[$i][$phase].seq==$pair[1-$i].expected)]|length) | add // 0;
def pairs:
  map(select(.completion!=null and .pair!=null)) | group_by(.pair) |
  {opposite_pairs:tally((map(.completion)|sort)==["continue","stop"]),
   first_complete_distinct:paired("first"), returned_complete_distinct:paired("returned"),
   first_other_gold_eos:other_gold("first"), returned_other_gold_eos:other_gold("returned")};
def compact:
  {rows:length, first:phase("first"), returned:phase("returned"),
   retried:tally(.retry), retry_steps:(map(select(.retry)|.returned.steps)|add // 0),
   stop:stop_survival, pairs:pairs};
compact + {by_order:(group_by(.order)|map({order:.[0].order}+compact)),
           by_wording:(group_by(.wording)|map({wording:.[0].wording}+compact))}
