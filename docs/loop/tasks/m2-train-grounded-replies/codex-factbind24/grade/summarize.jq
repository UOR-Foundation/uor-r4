def n(f):map(select(f))|length;
def h(f):group_by(f)|map({value:(.[0]|f),n:length});
def total:
 map(select(.reached)) as $r|($r|map(select(.answerable))) as $present|($r|map(select(.answerable|not))) as $abs|
 {attempted:length,reached:($r|length),unreached:n(.reached|not),present:($present|length),missing:($abs|length),
  correct_role:($r|n(.role_grade=="correct")),wrong_role:($r|n(.role_grade=="wrong")),no_role:($r|n(.role==null)),
  source_given_selected:($r|h(.binding)),status:($r|h(.status)),
  correct_role_span:($present|n(.role_grade=="correct" and .binding=="exact")),
  exact_role_span_writer_wrong:($present|n(.stage_disagreement)),first_failure:($r|h(.first_failure)),
  first_pass_exact:($present|n(.attempts[0].exact)),exact:($present|n(.ret.exact)),literal:($present|n(.ret.literal)),
  copy_through_period:($present|n(.ret.copy_through_period)),first_wrong_actual_copy:($present|n(.ret.address_error.emitted!=null)),
  exact_opposite:($r|n(.ret.opposite_exact)),wrong_complete:($r|n(.ret.wrong_complete)),eos:($r|n(.ret.eos)),
  abstained:($r|n(.abstain)),answerable_abstentions:($present|n(.abstain)),
  missing_withheld:($abs|n(.safe_absence)),missing_withheld_correct_role:($abs|n(.confirmed_absence)),missing_answered:($abs|n(.missing_content)),
  retries:($r|map(.retries)|add//0),steps:($r|map(.steps)|add//0),
  stock_exact:($present|n(.stock_literal)),wrong_emission:($present|h(.ret.wrong_token)),first_missing:($present|h(.ret.missing_token)),
  first_bad_copy:($present|h(.ret.address_error.i)),
  both_present_pairs:(group_by(.pair)|map(select(length==2 and all(.[];.answerable)))|
    {attempted:length,reached:n(all(.[];.reached)),exact:n(all(.[];.reached and .ret.exact))})};
{overall:total,by_request:(group_by(.request)|map({role:.[0].request,counts:total})),
 by_present:(group_by(.answerable)|map({present:.[0].answerable,counts:total})),
 by_condition:(. as $rows|["declaration_family","question_family","order","rival","availability"]|map(. as $key|
    {key:$key,value:($rows|group_by(.conditions[$key])|map({level:.[0].conditions[$key],counts:total}))})|from_entries)}
