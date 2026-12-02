def count(f):
  map(select(f)) | length;
def bins(f):
  group_by(f) | map({value:(.[0] | f), rows:length});
def error_key:
  if . == null then null else {index, action, source} end;
def arm_stats:
  {rows:length, retries:count(.retried), first_exact:count(.passes[0].exact),
   retained_exact:count(.passes[-1].exact), changed_reply_on_retry:count(.retried and .passes[0].reply != .passes[-1].reply),
   first_terminals:bins(.passes[0].terminal), retained_terminals:bins(.passes[-1].terminal),
   first_errors:bins(.passes[0].error|error_key), retained_errors:bins(.passes[-1].error|error_key),
   first_unresolved:bins(.passes[0].unresolved|length),
   first_entry:count(.passes[0].entry != null), first_direct:count(.passes[0].copy.mode == "direct"),
   first_direct_released:count(.passes[0].copy.mode == "direct" and .passes[0].copy.release != null),
   retained_direct:count(.passes[-1].copy.mode == "direct"),
   retained_direct_released:count(.passes[-1].copy.mode == "direct" and .passes[-1].copy.release != null),
   direct_first_resolutions:([.[] | .passes[0] | select(.copy.mode == "direct") | .resolutions[]] |
      group_by(.kind) | map({kind:.[0].kind,count:(map(.count)|add)}))};
def transitions:
  {rows:length,
   retained_baseline_pass:count(.baseline.passes[-1].exact),
   retained_regressions:count(.baseline.passes[-1].exact and (.direct.passes[-1].exact|not)),
   retained_recoveries:count((.baseline.passes[-1].exact|not) and .direct.passes[-1].exact),
   first_regressions:count(.baseline.passes[0].exact and (.direct.passes[0].exact|not)),
   first_recoveries:count((.baseline.passes[0].exact|not) and .direct.passes[0].exact),
   new_retry:count((.baseline.retried|not) and .direct.retried),
   avoided_retry:count(.baseline.retried and (.direct.retried|not)),
   direct_first_release_and_retry:count(.direct.passes[0].copy.mode == "direct" and
      .direct.passes[0].copy.release != null and .direct.retried),
   direct_source_path_changes:([.[] | select(.direct.passes[0].copy.mode == "direct") |
     {baseline_after_entry_action:.baseline.passes[0].after_entry.action,
      baseline_after_entry_source:.baseline.passes[0].after_entry.source,
      baseline_copy_mode:.baseline.passes[0].copy.mode,
      direct_after_entry_source:.direct.passes[0].after_entry.source,
      direct_next_lookup_action:.direct.passes[0].copy.next_lookup.action,
      direct_next_lookup_cursor:.direct.passes[0].copy.next_lookup.lookup_cursor}] | bins(.))};
def pair_stats:
  group_by(.pair) |
  {pairs:length,
   baseline_first_both:count(length==2 and all(.[];.baseline.passes[0].exact)),
   direct_first_both:count(length==2 and all(.[];.direct.passes[0].exact)),
   baseline_retained_both:count(length==2 and all(.[];.baseline.passes[-1].exact)),
   direct_retained_both:count(length==2 and all(.[];.direct.passes[-1].exact))};

group_by([.state,.id]) |
if all(.[]; length == 2 and (map(.arm)|sort) == ["baseline","direct"]) then
  map(sort_by(.arm) | .[0] as $b | .[1] as $d |
    {id:$b.id, state:$b.state, ending:$b.ending, intent:$b.intent, wording:$b.wording, pair:$b.pair,
     matched:$b.matched, baseline:$b,direct:$d})
else error("missing mode, state or duplicate scored row") end |
  def overview:
    {baseline:(map(.baseline)|arm_stats), direct:(map(.direct)|arm_stats), paired:transitions};
  {matched:(map(select(.matched)) |
      {overall:overview,pairs:pair_stats,
       endings:(group_by(.ending)|map({ending:.[0].ending} + overview + {pairs:pair_stats})),
       ending_intent_frame:(group_by([.ending,.intent,.wording])|
         map({ending:.[0].ending,intent:.[0].intent,wording:.[0].wording} + overview))}),
   crossed:(map(select(.matched|not)) | {overall:overview,pairs:pair_stats,endings:(group_by(.ending)|
      map({ending:.[0].ending} + overview))}),
   fixed:(group_by(.state) | map({state:.[0].state} + overview +
      {endings:(group_by(.ending)|map({ending:.[0].ending} + overview))})),
   total:overview}
