def summary:{exact,wrong,wrong_step,terminal,first_opener,form,opening_tokens,entry_gate,first,second,steps,
  state:.receipt.consumed,signals:.receipt.signals,recognition:.receipt.recognition,
  lookup_winner:.receipt.lookup.state_lookup.winner,emitted: .reply};
group_by([.stratum,.wording,.order])|map(sort_by(.pair)[0]|
 {id,pair,stratum,wording,mention,order,ending,terminal_wording,arms:(.arms|with_entries(.value|=last|.value|=summary))})
