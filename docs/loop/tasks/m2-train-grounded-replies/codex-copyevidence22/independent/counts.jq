def count(key):
  group_by(key)|map({label:(.[0]|key),rows:length});
def stats:
  {rows:length, retried:(map(select(.passes[0].discarded))|length),
    first_exact:(map(select(.passes[0].exact))|length),
    returned_exact:(map(select(.passes[-1].exact))|length),
    changed_tokens:(map(select(.passes[0].reply != .passes[-1].reply))|length),
    first_unresolved:(map(.passes[0].unresolved|length)|sort|group_by(.)|
      map({unresolved:.[0],rows:length})),
    first_terminals:(count(.passes[0].terminal)),
    returned_terminals:(count(.passes[-1].terminal)),
    first_wrong:(map(select(.passes[0].first_wrong != null))|
      count(.passes[0].first_wrong|{index,expected,actual,action})),
    returned_wrong:(map(select(.passes[-1].first_wrong != null))|
      count(.passes[-1].first_wrong|{index,expected,actual,action})),
    first_entry_proofs:(map(select(.passes[0].entry != null))|length),
    first_advance_spans:(map(select(.passes[0].advance != []))|length),
    first_entry_outcomes:([.[].passes[0].observation.entry|select(.!=null)]|count(.outcome)),
    first_advance_outcomes:([.[].passes[0].observation.advance[]?]|count(.outcome)),
    first_miss_resolutions:([.[].passes[0].miss_events[]|
      select(.resolution == "entry_alternative" or .resolution == "advance_alternative")] | count(.resolution))};
def table:
  group_by(.ending) | map({ending:.[0].ending, overall:stats,
    by_intent:(group_by(.intent)|map({intent:.[0].intent} + stats))});
def pairs:
  group_by(.pair) |
  {offered:length,
   first_exact_both:(map(select(length == 2 and all(.[];.passes[0].exact)))|length),
   returned_exact_both:(map(select(length == 2 and all(.[];.passes[-1].exact)))|length)};
([(.[0][]|. + {state:"nothing",matched:(.intent=="stop")}),
  (.[1][]|. + {state:"home",matched:(.intent=="continue")})]) as $rows |
 {matched:($rows|map(select(.matched))|{overall:stats, by_ending:table, pairs:pairs}),
  crossed:($rows|map(select(.matched|not))|{overall:stats, by_ending:table, pairs:pairs}),
  fixed_states:($rows|group_by(.state) | map({state:.[0].state, by_ending:table}))}
