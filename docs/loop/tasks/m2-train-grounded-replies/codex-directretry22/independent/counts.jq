def count(f): map(select(f))|length;
def bins(f): group_by(f)|map({value:(.[0]|f),rows:length});
def arms: "baseline","form","advance","both";
def attempts:
  {rows:length,retries:count(.retried),
   first_exact:count(.passes[0].exact),returned_exact:count(.passes[-1].exact),
   first_eos:count(.passes[0].terminal == "eos"),returned_eos:count(.passes[-1].terminal == "eos"),
   first_terminal:bins(.passes[0].terminal),returned_terminal:bins(.passes[-1].terminal),
   first_wrong:bins(.passes[0].first_wrong),returned_wrong:bins(.passes[-1].first_wrong),
   retry_reason_sets:([.[]|select(.retried)]|bins(.passes[0].unresolved | map(del(.source,.incoming_cursor)))),
   first_form_resolved:(map(.passes[0].form_resolved)|add),
   first_advance_resolved:(map(.passes[0].advance_resolved)|add),
   executed_retry_advance_resolved:([.[]|select(.retried)|.passes[1].advance_resolved]|add // 0),
   retry_reply_changes:count(.retried and .passes[0].reply != .passes[-1].reply)};
def moves($arm):
  {avoided:count(.baseline.retried and (.[$arm].retried|not)),
   added:count((.baseline.retried|not) and .[$arm].retried),
   first_recoveries:count((.baseline.passes[0].exact|not) and .[$arm].passes[0].exact),
   first_regressions:count(.baseline.passes[0].exact and (.[$arm].passes[0].exact|not)),
   recoveries:count((.baseline.passes[-1].exact|not) and .[$arm].passes[-1].exact),
   regressions:count(.baseline.passes[-1].exact and (.[$arm].passes[-1].exact|not)),
   changed_returned:count(.baseline.passes[-1].reply != .[$arm].passes[-1].reply)};
def pair_moves($arm):
  group_by(.pair) |
  {pairs:length,first_both:count(all(.[];.[$arm].passes[0].exact)),
   returned_both:count(all(.[];.[$arm].passes[-1].exact)),
   returned_pair_recoveries:count(any(.[];(.baseline.passes[-1].exact|not)) and all(.[];.[$arm].passes[-1].exact)),
   returned_pair_regressions:count(all(.[];.baseline.passes[-1].exact) and any(.[];(.[$arm].passes[-1].exact|not)))};
def overview:
  . as $rows | [arms as $arm |
    {arm:$arm, observed:($rows|map(.[$arm])|attempts), paired_with_baseline:($rows|moves($arm))}];

group_by([.state,.id]) |
if all(.[]; length == 4 and (map(.arm)|sort) == ["advance","baseline","both","form"]) then
  map(.[0] as $r |
    {id:$r.id,state:$r.state,ending:$r.ending,intent:$r.intent,wording:$r.wording,
     assignment:$r.assignment,pair:$r.pair,matched:$r.matched} + INDEX(.[];.arm))
else error("missing or duplicate state/arm") end |
if length == 512 and all(group_by(.state)[];length==256) and
   all(group_by([.state,.pair])[]; length==2 and (map(.intent)|sort)==["continue","stop"]) then .
else error("fixed-state pair census") end |
{matched:(map(select(.matched)) | {overall:overview, pairs:[arms as $a | {arm:$a}+pair_moves($a)],
   by_ending:(group_by(.ending)|map({ending:.[0].ending, arms:overview,pairs:[arms as $a | {arm:$a}+pair_moves($a)]})),
   by_ending_intent_wording:(group_by([.ending,.intent,.wording])|
     map({ending:.[0].ending,intent:.[0].intent,wording:.[0].wording,arms:overview}))}),
 crossed:(map(select(.matched|not)) | {overall:overview, pairs:[arms as $a | {arm:$a}+pair_moves($a)],
   by_ending_intent_wording:(group_by([.ending,.intent,.wording])|
     map({ending:.[0].ending,intent:.[0].intent,wording:.[0].wording,arms:overview}))}),
 fixed:(group_by(.state)|map({state:.[0].state,arms:overview,pairs:[arms as $a | {arm:$a}+pair_moves($a)]}))}
