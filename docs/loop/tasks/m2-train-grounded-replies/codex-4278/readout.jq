# Matched first-error movement. Absence of token divergence and termination
# are distinct, since the parent reaches the cap on some excluded commands.
def count_if(f): map(select(f)) | length;
def pos: if .first_wrong==null then null else .first_wrong.index+1 end;
def group_counts: group_by(.) | map({value:.[0],n:length});
def end_state($s):
  if $s==null then "turn_not_issued"
  elif $s.stop=="max_tokens" then "capped_without_eos"
  elif $s.stop=="reader_exhausted" then "exhausted_without_eos"
  elif $s.exact_through_eos==true then "exact_through_eos"
  elif $s.stop=="eos" then "ended_with_eos_and_wrong_content"
  else "other" end;
def moves($rows;$when):
  [$rows[]|(.base[$when]|pos) as $from|(.arm[$when]|pos) as $to|
    if $from==null and $to==null then "same_no_token_divergence"
    elif $from==null then "new_error" elif $to==null then "error_removed"
    elif $to>$from then "later" elif $to<$from then "earlier" else "same_index" end] | group_counts;
def fields($r): ($r.bound.fields // {}) * (($r.bound // {}) | with_entries(select(.key=="first_role" or .key=="pending")));
def bucket($r):
  if $r.original_grounded_eos_exact then "exact_source_and_eos"
  elif ($r.strict_take|not) then "no_grounded_writer_entry"
  elif ($r.returned.copied_first_registered_source|not) then "wrong_first_source"
  elif $r.returned.first_wrong!=null and $r.returned.boundary.verified_third==true and
       $r.returned.first_wrong.index==$r.returned.boundary.at then "first_wrong_at_third_release"
  else "other_after_entry" end;
def detail($rows):
 {n:($rows|length),first_attempt_moves:moves($rows;"first"),returned_moves:moves($rows;"returned"),
  first_attempt_positions:([$rows[].arm.first|pos]|group_counts),
  returned_positions:([$rows[].arm.returned|pos]|group_counts),
  first_attempt_terminal:([$rows[].arm.first|end_state(.)]|group_counts),
  returned_terminal:([$rows[].arm.returned|end_state(.)]|group_counts),
  matches_observed_prefix_but_has_no_eos:($rows|count_if(.arm.returned.first_wrong==null and
    (.arm.returned.stop=="max_tokens" or .arm.returned.stop=="reader_exhausted"))),
  missing_terminal_after:([$rows[].arm.returned|select(.first_wrong==null and
    (.stop=="max_tokens" or .stop=="reader_exhausted"))|{last_observed:(.ids|length),stop}]|group_counts),
  first_token_confusions:([$rows[].arm.returned.first_wrong|select(.!=null)|{position:(.index+1),expected:.expected_id,actual:.actual_id}]|
      group_counts|sort_by(-.n)|.[0:8]),
  cases_with_exact_original:($rows|count_if(.arm.original_grounded_eos_exact or .arm.original_defer_eos_exact)),
  returned_literal_through_eos:($rows|count_if(.arm.genuine_history and .arm.returned.exact_through_eos==true)),
  returned_caps:($rows|count_if(.arm.returned.stop=="max_tokens")),retries:($rows|count_if(.arm.retry)),
  first_attempt_steps:([$rows[].arm.second_turn.first_steps]|add//0),
  retry_steps:([$rows[].arm.second_turn.retry_steps]|add//0),
  returned_steps:([$rows[].arm.second_turn.returned_steps]|add//0)};
INDEX($native[0][];.id) as $base |
[$candidate[0][]|. as $row|{arm:$row,base:$base[$row.id]}] as $joined |
if ($joined|length)!=($base|length) or ($joined|count_if(.base==null))!=0 then
  error("unequal case set") else . end |
[$joined[]|select(.arm.expected_scope=="take")] as $ground |
[$joined[]|select(.arm.expected_scope=="defer")] as $excl |
{arm:$candidate[0][0].arm,cohort:$candidate[0][0].cohort,cases:($joined|length),
 changed_history:($joined|count_if(.arm.first_turn.output!=.base.first_turn.output)),
 grounded:detail($ground), excluded:detail($excl),
 grounded_breakdown:([$ground[]|bucket(.arm)]|group_counts),
 previously_missing:([$ground[]|select(.arm.prior_take_unobserved)]|
   {n:length,took:count_if(.arm.strict_take),exact:count_if(.arm.original_grounded_eos_exact),
    error_positions:([.[].arm.returned|pos]|group_counts)}),
 exact_scope_spans:($joined|count_if(.arm.original_bound_locations_exact)),
 role_field_correct:($ground|count_if(fields(.arm).first_role==.arm.role)),
 pending_field_correct:($ground|count_if(fields(.arm).pending==(if .arm.horizon==3 then "stop" else "continue" end))),
 source_bound_polarity:($joined|count_if(.arm.bound.binding!=null and
    (.arm.bound.binding.polarity=="affirmed")==(.arm.expected_scope=="take"))),
 exclusions:{explicit_defer:($excl|count_if(.arm.explicit_defer)),
    false_take:($excl|count_if(.arm.strict_take)),
    observed_status:([$excl[].arm.observed_scope]|group_counts),
    stock_equal:($excl|count_if(.arm.stock_returned.payload_equal)),
    stock_and_eos:($excl|count_if(.arm.genuine_history and .arm.stock_returned.exact_through_eos)),
    explicit_defer_stock_and_eos:($excl|count_if(.arm.original_defer_eos_exact))}}
