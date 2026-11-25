def pass($a; $grade):
  $grade.units[-1] as $job | $job.reads[0] as $value | $grade.first_wrong as $wrong |
  [$a.at_decision.opener.source, $a.at_decision.job.source,
   $job.connector.effective_read.source, $job.connector.native_copy.source,
   $value.effective_read.source, $value.ladder_selected_address, $job.expected_addresses[0],
   $value.home_entry.reason, $job.entry, $job.physical_through_period,
   $wrong.offset, $wrong.expected_piece, $wrong.actual_piece,
   $wrong.selected.native_copy.token, $wrong.selected.native_copy.source,
   $wrong.selected.ladder_selected_address, $wrong.selected.cursor.transition, $grade.stop];
($graded[0] | INDEX(.id)) as $rows |
(["script","declaration_order","wording","fact","attempt","generated_opener_source","repeated_job_source",
  "effective_is_source","is_copy_candidate_source","effective_value_source","value_ladder_source",
  "original_user_value_source","entry_refusal","value_entry","verified_to_period","first_wrong_offset",
  "expected","actual","error_copy_candidate_id","error_copy_candidate_source","error_ladder_source",
  "error_cursor","stop"] | @tsv),
(inputs | select(.completion=="continue") as $x | $rows[$x.id] as $g |
  ["first","returned"][] as $phase |
   ([$x.id,$x.declaration_order_label,$g.wording,$g.fact,$phase] +
    pass($x[if $phase=="first" then "first" else $x.returned end];$g.grade[$phase])) |
   map(if .==null then "none" else . end) | @tsv)
