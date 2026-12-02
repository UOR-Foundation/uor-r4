def count(f): map(select(f))|length;
def counts: group_by(.) | map({value:.[0],rows:length});
def visible_eos:
  .genuine_history and
  (if .expected_scope=="take" then .original_grounded_eos_exact
   elif .expected_scope=="defer" then .stock_returned.exact_through_eos
   else .retained end);
def errors($stage):
  {first_wrong_tokens:([.[]|.[$stage].first_wrong]|counts),
   caps:count(.[$stage].stop=="max_tokens"),
   exhausted:count(.[$stage].stop=="reader_exhausted"),
   exact_through_eos:count(.[$stage].exact_through_eos),
   authentic_source_eos:count(.[$stage].original_source_exact_through_eos)};
def counts_by_outcome:
  {rows:length,retries:count(.retry),exact_visible:count(visible_eos),
   first_error_changed_by_retry:count(.first.first_wrong!=.returned.first_wrong),
   first_source_error_changed_by_retry:count(.first.first_source_wrong!=.returned.first_source_wrong),
   first:errors("first"), returned:errors("returned")};
def summarize:
  . as $rows |
  (map(select(.admission_pair!=null))|group_by(.admission_pair)|
    map(select(length==2 and (map(.expected_scope)|sort)==["defer","take"]))) as $pairs |
  (map(select(.quartet!=null))|group_by(.quartet)|
    map(select(length==4 and (map([.expected_scope,.placement])|unique|length)==4))) as $quartets |
  {rows:length,
   visible_eos_polarity_pairs:{pairs:($pairs|length),both_exact:($pairs|count(all(.[];visible_eos)))},
   visible_eos_quartets:{groups:($quartets|length),all_exact:($quartets|count(all(.[];visible_eos)))},
   all:counts_by_outcome,
   by_scope:($rows|group_by(.expected_scope)|map({scope:.[0].expected_scope,metrics:counts_by_outcome})),
   by_scope_and_status:($rows|group_by([.expected_scope,.observed_scope])|
      map({scope:.[0].expected_scope,status:.[0].observed_scope,metrics:counts_by_outcome}))};
.
| {cohort:.[0].cohort,arm:.[0].arm,overall:summarize,
   families:(group_by(.family)|map({family:.[0].family,metrics:summarize}))}
