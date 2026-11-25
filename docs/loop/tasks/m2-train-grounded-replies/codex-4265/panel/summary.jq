def count($rows; test): [$rows[] | select(test)] | length;
def by_reason($rows; $attempt):
  [$rows[] | .[$attempt].first_error | select(.!=null)] |
  group_by([.offset,.reason,.expected,.actual]) |
  map({offset:.[0].offset,reason:.[0].reason,expected:.[0].expected,
       actual:.[0].actual,count:length}) |
  sort_by(-.count,.offset);
def pairs($rows; $key; $attempt; $score):
  [$rows[]|select(.[$key]!=null)] | group_by(.[$key]) |
  map(select(length==2 and (if $key=="role_pair" then .[0].requested_order!=.[1].requested_order
      else .[0].completion!=.[1].completion end))) as $pairs |
  {issued:($pairs|length),passed:count($pairs; all(.[]; .[$attempt][$score]==true))};
def aggregate($rows; $attempt):
  {issued:($rows|length),reached:count($rows;.reached),
   exact:count($rows;.[$attempt].exact==true),read_modes:($rows|group_by(.later_mode)|map({mode:.[0].later_mode,count:length})),
   raw_eos:count($rows;.[$attempt].stop=="eos"),raw_token_cap:count($rows;.[$attempt].stop=="max_tokens"),
   exhausted:count($rows;.[$attempt].stop=="reader_exhausted"),
   reply_steps:([$rows[]|.[$attempt].steps//0]|add//0),
   exact_with_sources:count($rows;.[$attempt]|.exact==true and .all_sourced==true),
   exact_with_cursors:count($rows;.[$attempt]|.exact==true and .all_cursors==true),
   first_role_correct:count($rows;.[$attempt].first_role_correct==true),
   third_period_oracle:count($rows;.[$attempt].decision.eligible==true),
   third_period_sourced:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.physical_period),
   third_period_verified:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.verified_period),
   action_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose==.completion),
   called_stop_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose=="stop"),
   called_home_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose=="home"),
   called_job_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose=="job"),
   fourth_body_through_period:count($rows;.[$attempt].units[3].body_text_exact==true),
   fourth_sourced_through_period:count($rows;.[$attempt].units[3].sourced_through_period==true),
   fourth_cursor_released:count($rows;.[$attempt].units[3].cursor_through_period==true),
   fourth_exact_through_eos_with_source:count($rows;.[$attempt].exact==true and
      .[$attempt].units[3].sourced_through_period==true),
   equal_id_wrong_address:count($rows;any(.[$attempt].units[]?;.same_id_rival)),
   action_pairs:pairs($rows;"pair";$attempt;"exact"),
   action_pairs_auth:pairs($rows;"pair";$attempt;"exact_authenticated"),
   requested_order_pairs:pairs($rows;"role_pair";$attempt;"exact"),
   requested_first_role_pairs:pairs($rows;"role_pair";$attempt;"first_role_correct")};
def report($rows):
  {first:aggregate($rows;"first"),returned:aggregate($rows;"returned"),
   first_errors:by_reason($rows;"first"),returned_errors:by_reason($rows;"returned"),
   retries:count($rows;.retry),
   first_stops_lost:count($rows;.retry and .completion=="stop" and .first.exact==true and .returned.exact!=true),
   turns_reached:count($rows;.reached),visible_returned_exact:count($rows;.visible_exact==true),
   first_turn_eos:count($rows;.earlier.stop=="eos")};
. as $rows |
{overall:report($rows),
 by_completion:($rows|group_by(.completion)|map({completion:.[0].completion,summary:report(.)})),
 by_order:($rows|group_by(.order)|map({declaration_order:.[0].order,summary:report(.)})),
 by_requested_order:($rows|group_by(.requested_order)|map({requested_order:.[0].requested_order,summary:report(.)}))}
