include "lexical";
($conditions[0]|INDEX(.id)) as $c|($addresses|INDEX(.id)) as $a|
[.[]|. as $row|select($c[.id].condition=="bound")|$a[.id] as $pair|
 .baseline.passes[-1].role_handoff.pending_action.reader_inference.locator as $loc|
 first($loc.candidates[]|select(.span==$loc.selected_span)).scope_gate as $gate|
 (enumerate($row.prompt;$gate.scope;$pieces[0]).candidates|map({span,value})|
   sort_by(.value,.span.byte_start)) as $scan|
 $gate.opening_tuple.addressed as $actual |
 ([$actual|{span:.referent_span,value:.referent},{span:.relation_span,value:.relation}]|
  sort_by(.value,.span.byte_start)) as $previous |
 {whole_span:$scan==$previous,foil_would_count:($scan|any(.[];
   ([.span.token_start,.span.token_end]==[$pair.referent.start,$pair.referent.end] or
    [.span.token_start,.span.token_end]==[$pair.relation.start,$pair.relation.end])))}] |
{rows:length,full_match:map(select(.whole_span))|length,foil_hits:map(select(.foil_would_count))|length}
