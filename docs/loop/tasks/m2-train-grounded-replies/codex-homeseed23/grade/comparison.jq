def n(f): map(select(f))|length;
def controls:
  {rows:length,attempt_counts_equal:n((map(.attempts|length)|unique|length)==1),
   identical_reads:n((map(.locator)|unique|length)==1),
   same_retry_disposition:n((map(.retry)|unique|length)==1),
   offered_trailing_foil_all_rival_attempts:n(.[2] as $row | ($row.attempts|length)>0 and
     all($row.attempts[]; .handoff.seed.proposed_source!=null and .handoff.seed.proposed_source==$row.foil.value_start)),
   refused_foil_all_rival_attempts:n(.[2] as $row | ($row.attempts|length)>0 and
     all($row.attempts[]; .handoff.seed.status=="wrong_address" and .handoff.seed.proposed_source==$row.foil.value_start)),
   native_exact_to_verified_inexact:n(.[0].attempts[-1].physical_exact==true and .[1].attempts[-1].physical_exact!=true),
   native_inexact_to_verified_exact:n(.[0].attempts[-1].physical_exact!=true and .[1].attempts[-1].physical_exact==true)};
($verified[0]|INDEX(.id)) as $v | ($rival[0]|INDEX(.id)) as $r |
[$native[0][]|[.,$v[.id],$r[.id]]] as $rows |
{overall:($rows|controls),by_foil_terminal:($rows|group_by([.[0].competitor,.[0].terminal])|map({
  foil:.[0][0].competitor,terminal:.[0][0].terminal,counts:controls})),
 noncomparable_attempts_or_proposals:[$rows[] as $t |
   select(($t|map(.attempts|length)|unique|length)!=1 or
     ($t[2].attempts|length)==0 or any($t[2].attempts[]; .handoff.seed.proposed_source!=$t[2].foil.value_start)) |
   {id:$t[0].id,attempt_counts:($t|map(.attempts|length)),expected_foil:$t[2].foil.value_start,
    proposed_by_attempt:[$t[2].attempts[].handoff.seed.proposed_source]}]}
