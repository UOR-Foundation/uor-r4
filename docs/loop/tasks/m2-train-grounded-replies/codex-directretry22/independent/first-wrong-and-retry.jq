def wrong_bins(f):
  [ .[] | f | select(.!=null) ] |
  group_by([.expected,.actual,.action,.form,.source]) |
  map({shape:(.[0]|del(.index)),offsets:([.[].index]|[min,max]),rows:length});
def unresolved_histogram:
  group_by(.) | map([.[0],length]);

group_by([.arm,.matched,.intent]) |
map({arm:.[0].arm,matched:.[0].matched,intent:.[0].intent,rows:length,
     retries:(map(select(.retried))|length),
     first_wrong:wrong_bins(.passes[0].first_wrong),
     returned_wrong:wrong_bins(.passes[-1].first_wrong),
     first_outstanding:([.[]|.passes[0].unresolved|length]|unresolved_histogram),
     retry_outstanding:([.[]|select(.retried)|.passes[1].unresolved|length]|unresolved_histogram),
     changed_reply:(map(select(.retried and .passes[0].reply != .passes[-1].reply))|length)})
