def freq(f): map(f)|group_by(.)|map({value:.[0],n:length});
def keys_of_interest: {entry,source_run,first_missing_address,terminal,full_addressed_span,first,expected,expected_piece,actual,actual_piece,after_home_period,exact,text};
def diag($p;$reads):
 ($reads|INDEX(.id)) as $ri |
 [ .rows[] as $r | $r.arms[$p] as $s | $ri[$r.id] as $l |
 {id:$r.id,intent:$r.intent,wording:$r.wording,entry:$s.entry,run:$s.source_run,
 span_width:$s.span_width_with_period,drop:($s.first_missing_address.offset//null),src_kind:($s.first_missing_address.actual.kind//null),
 lost_after_home_kind:$s.after_home_period.kind,lost_after_home_source:$s.after_home_period.source,lookup:$l.lookup_outcome,post_token:$l.after.emitted,
 rows_present:$l.rows_present,eligible_eos:$l.eligible_eos_slots,finished_text:$s.through_text,
 first:$s.first,expected:$s.expected,actual:$s.actual,terminal:$s.terminal}] |
 {activated_by_intent:([.[]|select(.entry!=null)]|group_by(.intent)|map({intent:.[0].intent,n:length,
   addressed_lengths:freq(.run),expected_widths:freq(.span_width),drop_displacement:freq(if .drop==null then null else .drop-.entry end),
   successor_kind_at_drop:freq(.src_kind),post_home:freq([.lookup,.lost_after_home_kind,.lost_after_home_source,.post_token]),
   present_rows:freq(.rows_present),eligible_slots:freq(.eligible_eos),terminal:freq(.terminal)})),
  errors_by_wording:(group_by([.intent,.wording])|map({intent:.[0].intent,wording:.[0].wording,n:length,
    first:freq(.first),wrong:freq([.expected,.actual]),source_eligible:([.[]|select(.entry!=null)]|length)}))};
{baseline:diag("baseline";$base[0]),copy:diag("copy";$copy[0]),release:diag("release";$release[0]),both:diag("both";$both[0]),
 example:(first(.rows[]|select(.intent=="continue" and .arms.both.entry!=null)) as $ex |
    [.rows[]|select(.pair_id==$ex.pair_id)|{id,intent,job,home,gold,home_span,arms:(.arms|with_entries(.value|=keys_of_interest))}])}
