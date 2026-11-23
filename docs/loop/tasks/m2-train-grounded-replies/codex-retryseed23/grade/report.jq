def n(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
def phases($attempt):
  map(.attempts[$attempt]|select(.!=null)) |
  {attempts:length,eos:n(.emitted_eos),literal_exact:n(.literal_exact),original_exact:n(.physical_exact),
   terminals:hist(.terminal),visible_first_wrong:hist(.literal_first_wrong.index),
   source_first_wrong:hist(.source_first_wrong.index),first_wrong_either:hist(.physical_first_wrong.index)};
def arm:
  {rows:length,reads:n(.locator.status=="accepted"),retries:n(.retry==true),
   reached:n(.retry_gate.reached),offers:hist(.retry_gate.offer.status),
   offered_home:n(.retry_gate.reached and .retry_gate.offer.proposed_source==.home.value_start),
   offered_foil:n(.retry_gate.reached and .retry_gate.offer.proposed_source==.foil.value_start),
   accepted_home:n(.retry_gate.reached and .retry_gate.offer.status=="latched" and .retry_gate.returned_address==.home.value_start),
   accepted_foil:n(.retry_gate.reached and .retry_gate.offer.status=="latched" and .retry_gate.returned_address==.foil.value_start),
   native_from_foil:n(.retry_gate.reached and .retry_gate.native_address==.foil.value_start),
   first:phases(0),returned:phases(-1)};
def measure:
  . as $rows | $rows|{rows:length,native:(map(.[0])|arm),verified:(map(.[1])|arm),rival:(map(.[2])|arm),
  matched_eligible:n(.[0].retry_gate.reached and .[1].retry_gate.offer.status=="latched" and .[2].retry_gate.offer.status=="wrong_address" and .[2].retry_gate.offer.proposed_source==.[2].foil.value_start),
  matched_source_recovered:n((.[0].attempts[-1].physical_exact!=true) and .[1].attempts[-1].physical_exact and (.[2].attempts[-1].physical_exact!=true)),
  matched_text_recovered:n((.[0].attempts[-1].literal_exact!=true) and .[1].attempts[-1].literal_exact and (.[2].attempts[-1].literal_exact!=true)),
  source_regressions:n(.[0].attempts[-1].physical_exact and (.[1].attempts[-1].physical_exact!=true))};
def groups(f): group_by(f)|map({group:(.[0]|f),counts:measure});
def residual($row):
  $row.attempts[-1] as $a |
  {id:$row.id,fact:$row.fact,wording:$row.wording,competitor:$row.competitor,owed:$row.owed,terminal:$row.terminal,
   gold:$row.expected_reply,returned:$a.decoded_reply,stop:$a.terminal,first_visible:$a.literal_first_wrong,
   first_source:$a.source_first_wrong,first_either:$a.physical_first_wrong,gate:$row.retry_gate};
($v[0]|INDEX(.id)) as $verified | ($r[0]|INDEX(.id)) as $rival |
[$n[0][] | [.,$verified[.id],$rival[.id]]] |
{overall:measure,by_fact_wording:groups([.[0].fact,.[0].wording]),by_wording:groups(.[0].wording),
 by_fact_wording_terminal:groups([.[0].fact,.[0].wording,.[0].terminal]),by_terminal:groups(.[0].terminal),
 by_foil:groups(.[0].competitor),by_opportunity:groups(.[0].retry_gate.reached),
 terminal_pairs:(group_by(.[0].pair)|{pairs:length,native:n(all(.[];.[0].attempts[-1].physical_exact==true)),
   verified:n(all(.[];.[1].attempts[-1].physical_exact==true)),rival:n(all(.[];.[2].attempts[-1].physical_exact==true))}),
 verified_residuals:[.[]|.[1]|select(.attempts[-1].physical_exact!=true)|residual(.)]}
