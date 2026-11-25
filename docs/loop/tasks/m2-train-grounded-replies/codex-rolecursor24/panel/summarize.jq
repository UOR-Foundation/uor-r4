def n(f): map(select(f)) | length;

def counts:
  group_by(.) | map({value:.[0],n:length});

def gen($rows; $arm; $attempt):
  [$rows[]|.[$arm][$attempt]] as $out |
  [$out[]|.units[]] as $units |
  [$out[]|.cursor_events[]] as $events |
  {exact:($out|n(.exact)), correct_openings:($out|n(.correct_opening)), emitted_steps:([$out[].steps]|add // 0),
   stops:([$out[].stop]|counts), first_wrong:([$out[].first_wrong]|counts),
   registered_sentence_units:([$rows[]|(.[$arm][$attempt].units|length)]|add // 0),
   source_entry_exact:($units|n(.entry=="exact")),
   source_entry_wrong_address:($units|n(.entry=="wrong_address")),
   source_entry_missing_address:($units|n(.entry=="missing_address")),
   source_entry_unreached:($units|n(.entry=="unreached")),
   source_equal_id_wrong_address:($units|n(.equal_id_wrong_address)),
   source_equal_id_named_decoy:($units|n(.equal_id_wrong_address and .named_decoy)),
   source_through_period:($units|n(.through_period)),
   source_through_period_with_correct_prefix:($units|n(.through_period and .prefix_exact_through_opener)),
   false_source_transfers:($units|n(.false_transfer)),
   connector_exact:($units|n(.connector.exact)),
   source_stalls:($units|n(.stalled)),
   source_reversals:($units|n(.reversed)),
   after_third_with_correct_prefix:($out|n(.after_third.previous_prefix_exact)),
   after_third_correct_branch:($out|n(.after_third.previous_prefix_exact and .after_third.actual==.after_third.expected)),
   cursor_events:([$events[].event.transition]|counts),
   cursor_clear_reasons:([$events[]|select(.event.transition=="cleared")|.event.reason]|counts),
   cursor_acquired_without_connector:($events|n(.event.transition=="acquired" and .prior_transition!="connector")),
   cursor_transition_address_disagreement:($events|n(
     (.event.transition=="connector" or .event.transition=="acquired" or
       .event.transition=="advanced" or .event.transition=="released") and .address != .event.source
   ))};

def arm($rows; $k):
  {reached:($rows|n(.[$k].reached)),
   first:gen($rows;$k;"first"), returned:gen($rows;$k;"returned"),
   reached_earlier_eos:($rows|n(.[$k].earlier_stop == "eos")),
   same_earlier_reply_as_baseline:($rows|n(.[$k].earlier_reply==.baseline.earlier_reply
      and .[$k].earlier_stop==.baseline.earlier_stop)),
   exact_pairs_distinct:($rows|group_by(.pair)|n(length==2 and all(.[];.[$k].returned.exact)
      and (map(.[$k].reply)|unique|length)==2)),
   process_exits:([$rows[].[$k].exit]|counts),
   retried:($rows|n(.[$k].retry)), earlier_retried:($rows|n(.[$k].earlier_retry)),
   acquisitions:($rows|n(.[$k].role_acquisition!=null)),
   false_opening_changes:($rows|n(.baseline.returned.correct_opening and .[$k].returned.correct_opening==false)),
   exact_gains:($rows|n(.baseline.returned.exact==false and .[$k].returned.exact)),
   exact_losses:($rows|n(.baseline.returned.exact and .[$k].returned.exact==false)),
   first_wrong_movement:([$rows[]|
     if .baseline.returned.exact and .[$k].returned.exact then "kept_exact"
     elif .baseline.returned.exact then "regressed"
     elif .[$k].returned.exact then "became_exact"
     elif .[$k].returned.first_wrong.offset > .baseline.returned.first_wrong.offset then "later"
     elif .[$k].returned.first_wrong.offset < .baseline.returned.first_wrong.offset then "earlier"
     else "same_offset" end
   ]|counts)};

def summary:
  . as $rows | {issued:length, pairs:(group_by(.pair)|n(length==2)),
    baseline:arm($rows;"baseline"),role_only:arm($rows;"role_only"),
    cursor_only:arm($rows;"cursor_only"),combined:arm($rows;"combined")};

{overall:summary, by_style:(group_by(.style)|map({style:.[0].style} + summary)),
  by_role:(group_by(.role)|map({role:.[0].role} + summary)),
  by_wording:(group_by(.wording)|map({wording:.[0].wording} + summary))}
