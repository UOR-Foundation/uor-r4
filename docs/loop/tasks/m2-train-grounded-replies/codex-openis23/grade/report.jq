def n(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
def phase($i): map(.attempts[$i]|select(.!=null)) |
 {attempts:length,eos:n(.emitted_eos),text_exact:n(.literal_exact),value_source_exact:n(.physical_exact),
  original_exact:n(.original_exact),terminal:hist(.terminal),first_visible:hist(.literal_first_wrong.index),
  first_value_address:hist(.source_first_wrong.index),first_address:hist(.original_first_wrong.index),first_either:hist(.joined_first_wrong.index)};
def arm:
 {rows:length,reads:n(.locator.status=="accepted"),actual_attempts:(map(.attempts|length)|add),
  retried:n(.retry),opportunities:n(.open_gate.opportunity),unreached_opportunities:n(.open_gate.opportunity and (.open_gate.reached|not)),reached:n(.open_gate.reached),offers:hist(.open_gate.offer.status),
  reached_authentic:n(.open_gate.reached and .open_gate.actual_source==.open_gate.expected_source),
  missed_opportunities:n(.open_gate.reached and .open_gate.actual_source!=.open_gate.expected_source),
  first:phase(0),second:phase(1),returned:phase(-1)};
def paired($i):
 {recovered:n((.[0].attempts[$i].original_exact|not) and .[1].attempts[$i].original_exact and (.[2].attempts[$i].original_exact|not)),
  regressed:n(.[0].attempts[$i].original_exact and (.[1].attempts[$i].original_exact|not)),
  preserved_native_exact:n(.[0].attempts[$i].original_exact and .[1].attempts[$i].original_exact),
  text_recovered:n((.[0].attempts[$i].literal_exact|not) and .[1].attempts[$i].literal_exact and (.[2].attempts[$i].literal_exact|not)),
  text_regressed:n(.[0].attempts[$i].literal_exact and (.[1].attempts[$i].literal_exact|not))};
def measure:
 {rows:length,native:(map(.[0])|arm),verified:(map(.[1])|arm),rival:(map(.[2])|arm),
  first_paired:paired(0),returned_paired:paired(-1),
  opposing_offers:n(.[0].open_gate.reached and .[1].open_gate.offer.status=="latched" and .[2].open_gate.offer.status=="wrong_address"),
  retries_eliminated:n(.[0].retry and (.[1].retry|not)),retries_introduced:n((.[0].retry|not) and .[1].retry)};
def groups(f): group_by(f)|map({group:(.[0]|f),counts:measure});
($v[0]|INDEX(.id)) as $v|($r[0]|INDEX(.id)) as $r|
[$n[0][]|[.,$v[.id],$r[.id]]]|
{overall:measure,by_wording:groups(.[0].wording),by_fact_wording:groups([.[0].fact,.[0].wording]),
 by_terminal:groups(.[0].terminal),by_foil:groups(.[0].competitor),by_owed:groups(.[0].owed),
 terminal_pairs:(group_by(.[0].pair)|{pairs:length,native:n(all(.[];.[0].attempts[-1].original_exact)),
  verified:n(all(.[];.[1].attempts[-1].original_exact)),rival:n(all(.[];.[2].attempts[-1].original_exact))}),
 verified_residuals:[.[]|.[1]|select(.attempts[-1].original_exact!=true)|
  {id,fact,wording,terminal,expected_reply,open_gate,attempts}]}
