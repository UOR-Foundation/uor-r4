def n(f): map(select(f))|length;
def freq(f): map(f)|group_by(.)|map({pattern:.[0],n:length});
def results:
 {n:length,exact_patterns:freq([.arms.base.exact,.arms.entry.exact,.arms.eos.exact,.arms.both.exact]),
  both_required:n(.arms.both.exact and (.arms.entry.exact|not) and (.arms.eos.exact|not)),
  matched_prefix_fourth:([.[]|select(.arms.base.opened)]|{
    n:length,release_lookups:([.[]|[.arms.base.fourth_release,.arms.entry.fourth_release,.arms.eos.fourth_release,.arms.both.fourth_release]|map(.!=null)]|freq(.)),
    source_ranges:freq(.home_span),source_widths:freq(.expected_sources|length)})};
group_by(.intent)|map({key:.[0].intent,value:results})|from_entries
