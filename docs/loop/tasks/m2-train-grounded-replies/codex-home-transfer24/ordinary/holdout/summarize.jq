def n(f): map(select(f)) | length;
def statistics($key):
 {exact:n(.[$key].exact),reached:n(.[$key].reached),earlier_assistant_eos:n(.[$key].genuine_eos),
  pairs_both_complete_distinct:(group_by(.pair)|n(length==2 and all(.[];.[$key].exact) and (map(.[$key].reply)|unique|length)==2)),
  stops:(group_by(.[$key].stop)|map({stop:.[0][$key].stop,n:length})),
  first_errors:([.[]|select(.[$key].exact|not)|.[$key].first] | group_by([.offset,.expected,.actual,.reason])|map(.[0]+{n:length})),
  steps:(map(.[$key].steps)|add)};
{issued:length, pairs:(map(.pair)|unique|length), stock:statistics("stock"), candidate:statistics("candidate"),
 same_first_assistant:n(.same_history),movement:(group_by(.movement)|map({movement:.[0].movement,n:length})),
 by_role:(group_by(.role)|map({role:.[0].role,issued:length,stock:n(.stock.exact),candidate:n(.candidate.exact)}))}
