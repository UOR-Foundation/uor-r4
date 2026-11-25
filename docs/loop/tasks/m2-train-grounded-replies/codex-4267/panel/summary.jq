def count($rows; test): [$rows[] | select(test)] | length;
def by_reason($rows; $attempt):
  [$rows[] | (.[$attempt].first_error // .unreached_error) | select(.!=null)] |
  group_by([.offset,.reason,.expected,.actual]) |
  map({offset:.[0].offset,reason:.[0].reason,expected:.[0].expected,
       actual:.[0].actual,count:length}) |
  sort_by(-.count,.offset);
def pairs($rows; $key; $attempt; $score):
  [$rows[]|select(.[$key]!=null)] | group_by(.[$key]) |
  map(select(length==2 and (if $key=="role_pair" then .[0].requested_order!=.[1].requested_order
      else .[0].completion!=.[1].completion end))) as $pairs |
  {issued:($pairs|length),passed:count($pairs; all(.[]; .[$attempt][$score]==true))};
def release_opportunity($attempt):
  .[$attempt].decision.eligible==true and .[$attempt].decision.verified_period==true;
def release_pairs($rows; $attempt):
  [$rows[] | select(.pair!=null)] | group_by(.pair) |
  map(select(length==2)) as $pairs |
  {issued:($pairs|length),
   both_authenticated:count($pairs; all(.[]; release_opportunity($attempt))),
   both_authenticated_and_correct:count($pairs; all(.[]; release_opportunity($attempt) and
       .[$attempt].decision.chose==.completion))};
def admission_vote_correct:
  .admission.learned==true and
  (if .expected_admission=="defer" then .admission.explicit_zero_token_defer
   elif .expected_admission=="take" then .admission.matched_target==1 and .admission.took_over
   else false end);
def admission_pairs($rows):
  [$rows[] | select(.admission_pair!=null)] | group_by(.admission_pair) |
  map(select(length==2)) as $pairs |
  {issued:($pairs|length),
   both_reached:count($pairs; all(.[]; .reached)),
   operationally_distinguished:count($pairs; all(.[]; .reached and
     .admission.took_over==(.expected_admission=="take"))),
   learned_vote_and_dispatch_correct:count($pairs; all(.[]; admission_vote_correct))};
def policy($rows):
  {operative_take_expected:count($rows; .expected_admission=="take" and .admission.took_over),
   explicit_defer_expected:count($rows; .expected_admission=="defer" and .admission.explicit_zero_token_defer),
   pre_output_deferral_expected:count($rows; .expected_admission=="defer" and .admission.pre_output_deferral),
   pre_output_deferral_on_positive:count($rows; .expected_admission=="take" and .admission.pre_output_deferral),
   explicit_defer_on_positive:count($rows; .expected_admission=="take" and .admission.explicit_zero_token_defer),
   takeover_on_negative:count($rows; .expected_admission=="defer" and .admission.took_over),
   no_match:count($rows; .admission.event=="policy_no_match"),
   no_eligible_declarations:count($rows; .admission.no_eligible_declarations),
   admitted_no_action:count($rows; .admission.event=="admitted_no_action"),
   vote_and_dispatch_correct:count($rows; admission_vote_correct),
   selected_opening:count($rows; .routing.opening!=null),
   release_reached:count($rows; .routing.release_reached==true),
   selected_release:count($rows; .routing.released!=null),
   events:($rows|group_by(.admission.event)|map({event:.[0].admission.event,rows:length})),
   qualifier_pairs:admission_pairs($rows)};
def aggregate($rows; $attempt):
  {issued:($rows|length),reached:count($rows;.reached),
   target_rows:count($rows;(.target|length)>0),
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
   action_at_verified_third:count($rows;release_opportunity($attempt) and .[$attempt].decision.chose==.completion),
   action_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose==.completion),
   called_stop_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose=="stop"),
   called_home_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose=="home"),
   called_job_at_third:count($rows;.[$attempt].decision.eligible and .[$attempt].decision.chose=="job"),
   fourth_body_through_period:count($rows;.[$attempt].units[3].body_text_exact==true),
   fourth_sourced_through_period:count($rows;.[$attempt].units[3].sourced_through_period==true),
   fourth_cursor_released:count($rows;.[$attempt].units[3].cursor_through_period==true),
   fourth_exact_through_eos_with_fourth_source:count($rows;.[$attempt].exact==true and
      .[$attempt].units[3].sourced_through_period==true),
   fourth_exact_through_eos_all_cursors:count($rows;.[$attempt].exact_authenticated==true and
      .[$attempt].units[3].cursor_through_period==true),
   equal_id_wrong_address:count($rows;any(.[$attempt].units[]?;.same_id_rival)),
   action_pairs:pairs($rows;"pair";$attempt;"exact"),
   action_pairs_auth:pairs($rows;"pair";$attempt;"exact_authenticated"),
   release_pairs:release_pairs($rows;$attempt),
   requested_order_pairs:pairs($rows;"role_pair";$attempt;"exact"),
   requested_order_pairs_auth:pairs($rows;"role_pair";$attempt;"exact_authenticated"),
   requested_first_role_pairs:pairs($rows;"role_pair";$attempt;"first_role_correct")};
def report($rows):
  {first:aggregate($rows;"first"),returned:aggregate($rows;"returned"),
   admission:policy($rows),
   first_errors:by_reason($rows;"first"),returned_errors:by_reason($rows;"returned"),
   retries:count($rows;.retry),
   first_stops_lost:count($rows;.retry and .completion=="stop" and .first.exact==true and .returned.exact!=true),
   turns_reached:count($rows;.reached),visible_returned_exact:count($rows;.visible_exact==true),
   first_turn_steps:([$rows[]|.earlier.first_steps+.earlier.retry_steps]|add//0),
   first_turn_eos:count($rows;.earlier.stop=="eos")};
. as $rows |
{overall:report($rows),
 by_completion:($rows|group_by(.completion)|map({completion:.[0].completion,summary:report(.)})),
 by_order:($rows|group_by(.order)|map({declaration_order:.[0].order,summary:report(.)})),
 by_requested_order:($rows|group_by(.requested_order)|map({requested_order:.[0].requested_order,summary:report(.)})),
 by_kind:($rows|group_by(.kind)|map({kind:.[0].kind,summary:report(.)})),
 by_family:($rows|group_by(.family)|map({family:.[0].family,summary:report(.)}))}
