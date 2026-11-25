def n(f): map(select(f))|length;
def exact_pairs($pass):
  map(select(.completion!=null))|group_by(.pair)|
  n(length==2 and (map(.completion)|sort)==["continue","stop"]
    and (map(.expected_text)|unique|length)==2 and all(.[];.[$pass].exact));
def boundary_pairs($pass):
  map(select(.completion!=null))|group_by(.pair)|
  n(length==2 and (map(.completion)|sort)==["continue","stop"] and
    all(.[];.[$pass].decision.correct==true) and (map(.[$pass].decision.actual)|unique|length)==2);
def choice($pass):
  [.[]|select(.[$pass].decision.physical_home==true and .[$pass].decision.prior_exact==true)] |
  {eligible:length,
   selected:n(.[$pass].decision.action.decision=="selected"),
   abstained:n(.[$pass].decision.action.decision=="abstained"),
   selected_correct:n(.[$pass].decision.action.decision=="selected" and
     .[$pass].decision.action.action==(if .completion=="stop" then "stop" else "repeat" end)),
   selected_incorrect:n(.[$pass].decision.action.decision=="selected" and
     .[$pass].decision.action.action!=(if .completion=="stop" then "stop" else "repeat" end)),
   selected_repeat_at_generated_start:n(.[$pass].decision.action.action=="repeat" and
     .[$pass].decision.action.decision=="selected" and .[$pass].decision.observed_reads[0].address==.prompt_tokens and
     .[$pass].decision.actual==.[$pass].decision.prefix[0]),
   native_hook_unused:n(.[$pass].decision.action==null),
   emitted_stop:n(.[$pass].decision.actual==1),
   emitted_first_opener:n(.[$pass].decision.actual==.[$pass].decision.prefix[0])};
def observations($pass):
  {exact:n(.[$pass].exact),ending_in_eos:n(.[$pass].termination=="eos"),
   exact_stops:n(.completion=="stop" and .[$pass].exact),
   exact_repeats:n(.completion=="continue" and .[$pass].exact),
   complete_pairs:exact_pairs($pass),opposite_boundary_pairs:boundary_pairs($pass),
   verified_home_releases:n(.[$pass].decision.physical_home==true and .[$pass].decision.prior_exact==true
      and .[$pass].decision.verified_entry=="admitted" and .[$pass].decision.released.transition=="released"),
   boundary_correct:n(.[$pass].decision.correct==true),choices_at_intact_home:choice($pass),
   steps:(map(.[$pass].steps)|add//0),
   wrong:([.[].[$pass].wrong|select(.!=null)|[.offset,.expected_piece,.actual_piece]]|group_by(.)|map({at:.[0],n:length})),
   action_events:([.[].[$pass].actions[]|.event|{action,decision,reason}]|group_by(.)|map({event:.[0],n:length}))};
def counts:
  {arm:.[0].arm,issued:length,pair_count:(map(select(.completion!=null))|group_by(.pair)|
      n(length==2 and (map(.completion)|sort)==["continue","stop"])),
   reached:n(.reached),retried:n(.retry),first:observations("first"),returned:observations("returned"),
   exact_stops_under_retry:n(.completion=="stop" and .retry and .first.exact),
   kept_stops_on_retry:n(.completion=="stop" and .retry and .first.exact and .returned.exact),
   lost_stops_on_retry:n(.completion=="stop" and .retry and .first.exact and (.returned.exact|not)),
   gained_stops_on_retry:n(.completion=="stop" and .retry and (.first.exact|not) and .returned.exact),
   kept_without_retry:n(.completion=="stop" and (.retry|not) and .first.exact and .returned.exact),
   retry_steps:(map(select(.retry)|.returned.steps)|add//0)};
{overall:(group_by(.arm)|map(counts)),by_order:(group_by([.order,.arm])|map({order:.[0].order}+counts)),
 by_wording:(group_by([.wording,.arm])|map({wording:.[0].wording}+counts)),
 by_completion:(group_by([.completion,.arm])|map({completion:.[0].completion}+counts))}
