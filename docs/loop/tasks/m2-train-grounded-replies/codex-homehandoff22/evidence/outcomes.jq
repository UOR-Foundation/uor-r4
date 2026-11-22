def count(f): map(select(f))|length;
def hist: group_by(.)|map({value:.[0],n:length});
def arm($key;$pass):
 {replies:length,entered:count(.[$key][$pass].addressed_second),
  home_text:count(.[$key][$pass].surface_second),home_release:count(.[$key][$pass].period.verified_release),
  following_after_release:([.[]|.[$key][$pass].period|select(.verified_release)|.following.emitted]|hist),
  exact_stops:count(.intent=="stop" and .[$key][$pass].exact),
  exact_continues:count(.intent=="continue" and .[$key][$pass].exact),
  matched_pairs:(group_by(.pair)|count(length==2 and all(.[];.[$key][$pass].exact))),
  fourth_home:count(.[$key][$pass].addressed_fourth),
  statuses:([.[]|.[$key][$pass].handoff.event.status]|hist),
  wrongs:([.[]|.[$key][$pass].first_wrong|select(.!=null)|{index,expected,actual}]|hist)};
def panel:
 . as $data | [("baseline","handoff","wrong") as $key | {arm:$key,first:($data|arm($key;"first")),returned:($data|arm($key;"returned"))}];
{arms:panel,cohorts:(group_by(.cohort)|map({cohort:.[0].cohort,arms:panel})),
 first_error_transitions:([.[]|{cohort,baseline:(.baseline.returned.first_wrong|if .==null then null else {index,expected,actual} end),
 handoff:(.handoff.returned.first_wrong|if .==null then null else {index,expected,actual} end)}]|hist)}
