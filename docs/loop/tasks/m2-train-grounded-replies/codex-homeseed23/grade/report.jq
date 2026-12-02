def phase: {attempts:.count,eos:.emitted_eos,text_exact:.literal_exact,source_exact:.physical_exact,
  terminals,handoff,proposal,first_bad_text,first_bad_address};
def arm:
  {rows:.overall.rows,generated:.overall.generated,retries:.overall.retries,
   first:(.overall.first|phase),returned:(.overall.returned|phase),all_attempts:(.overall.all_attempts|phase),paired,
   by_terminal_foil:(.by_terminal_and_foil|map({condition,rows:.counts.rows,retries:.counts.retries,
     first:(.counts.first|{text_exact:.literal_exact,source_exact:.physical_exact}),
     returned:(.counts.returned|{actual_eos:.emitted_eos,text_exact:.literal_exact,source_exact:.physical_exact})})),witnesses};
{matched_controls:$c[0],native:($n[0]|arm),verified:($v[0]|arm),rival:($r[0]|arm)}
