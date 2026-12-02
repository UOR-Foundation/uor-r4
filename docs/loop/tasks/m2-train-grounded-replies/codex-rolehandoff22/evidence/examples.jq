def details:
 {exact,wrong,wrong_step,terminal,first_opener,form,first,first_release_step,second,second_release_step,third,fourth,
  selected:.receipt.inferred,consumed:.receipt.consumed,opening_winner:.receipt.lookup.state_lookup.winner,
  source_handoff:(.handoff|if .==null then null else
   {status,home_entry,home_period,release:(.release|if .==null then null else
    {index,period,live_lookup_outcome:.lookup.outcome,live_lookup_winner:.lookup.winner,emitted_token,emitted_source,job_selected} end),job_entry,job_period} end),reply};
group_by([.stratum,.wording,.order,.fourth])|map(sort_by(.pair)[0]|
 {id,pair,stratum,wording,order,ending,fourth,arms:(.arms|with_entries(.value |= last|.value |= details))})
