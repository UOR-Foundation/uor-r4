def counts(f): group_by(f) | map({value:(.[0]|f), count:length});
def per_pass:
  {exact: ([.[]|select(.first_wrong==null)]|length),
   baseline_exact: ([.[]|select(.base_wrong==null)]|length),
   terminal: counts([.latch,.terminal,.base_terminal]),
   first_wrong:counts([.latch,.first_wrong,.gold,.emitted,.first_wrong_fallback]),
   baseline_first_wrong:counts(.base_wrong),
   controls:counts([.latch,.wrong,.ladder]),
   supplies:counts(.third|if .==null then null else del(.index) end),
   releases:([.[]|select(.latch=="latched")] |
     counts([.release.state,.release.outcome,.release.stock,.release.emitted,.release.fallback,
             .probe_placement,.probe_same_native_opener]))};
{intents:(group_by(.intent)|map({intent:.[0].intent,rows:length,
      first:([.[].passes[0]]|per_pass), retained:([.[].passes[-1]]|per_pass)})),
 retry:counts(.passes | length),
 next:([.[].passes[]]|counts(.next))}
