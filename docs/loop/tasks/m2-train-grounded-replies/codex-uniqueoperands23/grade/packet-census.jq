include "candidates";

def need($ok;$message): if $ok then . else error($message+": "+(.id // "packet")) end;
def check_counts($claims):
  need(.rows==848 and (.cases|group_by(.block_id)|length)==8 and
    ((.cases|group_by(.condition)|map({key:.[0].condition,value:length})|from_entries)==$claims) and
    (.cases|map(select(.condition=="competing_mixed_relation" and .expected_tuple.target==1))|length)==8 and
    (.cases|map(select(.condition=="bound"))|group_by([.carrier,.expected_tuple,.requested_action,.placement]) |
      length==72 and all(.[];length==8)); "fresh bound and control census");
def physical_witness($row;$coords;$axis):
  ($row[$axis] | map({value,byte_range:.span.byte_range,
    token_range:.span.token_range,ids:.span.ids}) | sort) ==
  ($coords[$axis] | map({value,byte_range:[.span.byte_start-1,.span.byte_end-1],
    token_range:[.span.token_start,.span.token_end],ids:.span.token_ids}) | sort);
def distribution:
  {absent:16,bound:576,competing_mixed_relation:16,competing_owned_referent:16,competing_referent:16,
   competing_same_relation:16,conflict:16,interrupted_referent:16,malformed:16,
   other_referent:16,overlapping_referent:16,prohibition:32,unbound:32,
   unsafe_double_negative:32,unsupported:16};
def competition:
  ["competing_mixed_relation","competing_owned_referent","competing_referent",
   "competing_same_relation","interrupted_referent","overlapping_referent"];

check_counts(distribution) |
.cases |= map(. as $row |
  ($row.conditions_by_span[($row.address.command.start|tostring)] // null) as $primary |
  $primary.spans.qualifier as $qualifier |
  if (competition|index($row.condition))==null then .
  else
    need($qualifier!=null and $row.gold==null and $row.owed==null and
      $row.supplies.correct.referent==null and $row.supplies.wrong.referent==null;
      "ambiguous intake must have no guessed gold or sidecars") |
    candidate_census($row;{text:$qualifier.text,start:($qualifier.byte_range[0]+1)}) as $physical |
    $physical.referent_candidates as $referents | $physical.relation_candidates as $relations |
    (if $row.condition=="interrupted_referent" then
      {referent_candidates:$primary.candidate_spans.referents,relation_candidates:$primary.candidate_spans.relations}
      else $row.adjudication end) as $declared |
    need(physical_witness($declared;$physical;"referent_candidates") and
         physical_witness($declared;$physical;"relation_candidates") and
         all(["referent_candidates","relation_candidates"][]; . as $axis |
           ($declared[$axis]|map({value,span:.native_span})|sort)==($physical[$axis]|sort));
      "frozen control candidate address differs from reconstructed prompt") |
    need(if $row.condition=="competing_mixed_relation" then
           ($referents|length)==1 and ($relations|map(.value)|unique)==["at_least","exactly"]
         elif $row.condition=="competing_same_relation" then
           ($referents|length)==1 and ($relations|length)>1 and ($relations|map(.value)|unique|length)==1
         elif $row.condition=="overlapping_referent" then
           ([$referents[]|.span.byte_start]|unique|length)==1 and
           ([$referents[]|.span.byte_end]|unique|length)>1 and ($relations|length)==1
         else
           ([$referents[]|.span.byte_start]|unique|length)>1 and ($referents|map(.value)|unique|length)==1 and
           ($relations|length)==1
         end;
      "control lexical multiplicity is vacuous") |
    need(if $row.condition=="interrupted_referent" then
           $row.adjudication.scope=="rejected" and $row.adjudication.expected_unique_status=="not_reached"
         else $row.adjudication.scope=="accepted" and $row.adjudication.expected_unique_status=="multiple_candidates"
         end;
      "control scope and expected selection stage disagree")
  end) |
del(.cases)
