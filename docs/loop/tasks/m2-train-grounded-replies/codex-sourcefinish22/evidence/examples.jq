def compact:
 {at,wrong,exact,prefix_exact,suffix_wrong,suffix_exact,actual_order,branch,winner,
  selection:.finish.selected,effective:.finish.effective,inventory:.finish.inventory,
  operator_witness:.finish.operator_only,status:.finish.status,queue:.finish.finish_queued_at,
  reads:.finish.reads,release:.finish.release,consume:.finish.finish_consumed_at,
  output:.reply,terminal};
group_by([.wording,.order])|map(sort_by(.ending,.order_pair)[0]|
 {id,pair:.order_pair,ending,wording,order,fourth,arms:(.arms|with_entries(.value|=last|.value|=compact))})
