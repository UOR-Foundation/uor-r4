def hist: group_by(.)|map({value:.[0],rows:length});
def n(f): map(select(f))|length;
def pass:
 {rows:length,opened:n(.opened),emits_live:n(.emits_live),addressed_live:n(.addressed_live),
  emits_live_in:n(.emits_live_in),addressed_live_in:n(.addressed_live_in),
  second_home_entry:n(.second.entered_user),second_home_text:n(.second.through_period_surface),
  second_home_copy:n(.second.through_period_physical),
  fourth_home_text:n(.fourth.through_period_surface),fourth_home_copy:n(.fourth.through_period_physical),
  exact:n(.exact),terminal:(map(.terminal)|hist),wrong:([.[].first_wrong|select(.!=null)|{relative_to_you,expected,actual}]|hist),
  offsets:([.[].first_wrong|select(.!=null)|.index]|hist)};
def panel:
  {rows:length,first:(map(.passes[0])|pass),retained:(map(.passes[-1])|pass),retries:n(.retry),
   stops:n(.intent=="stop" and .passes[-1].exact),continues:n(.intent=="continue" and .passes[-1].exact),
   pairs:(group_by(.pair)|n(length==2 and all(.[];.passes[-1].exact)))};
{all:panel,by_cohort:(group_by(.cohort)|map({cohort:.[0].cohort}+panel)),
 by_wording:(group_by(.wording)|map({wording:.[0].wording}+panel))}
