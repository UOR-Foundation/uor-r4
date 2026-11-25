def pass($a; $grade):
  [$a.at_decision.job.source, $a.at_decision.connector.source, $a.at_decision.first_value.source,
   $grade.copies[-1].entry, $grade.copies[-1].physical_through_period,
   $grade.wrong.offset, $grade.wrong.expected_piece, $grade.wrong.actual_piece, $grade.stop];
($graded | INDEX(.id)) as $rows |
(["script","declaration_order","wording","fact","attempt","repeated_job_source","is_source","value_entry_source","value_entry","verified_to_period","first_wrong_offset","expected","actual","stop"] | @tsv),
(inputs | select(.completion=="continue") as $x | $rows[$x.id] as $g |
  ["first","returned"][] as $phase |
   ([$x.id,$x.declaration_order_label,$g.wording,$g.fact,$phase] +
    pass($x[if $phase=="first" then "first" else $x.returned end];$g[$phase])) |
   map(if .==null then "none" else . end) | @tsv)
