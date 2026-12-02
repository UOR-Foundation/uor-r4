def n(cond):map(select(cond))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def passstats($a;$i):
 {exact:n(.[$a][$i].exact),eos:n(.[$a][$i].terminal=="eos"),full_source:n(.[$a][$i].consecutive),
  direct_handoffs:n(.[$a][$i].copy_mode=="direct"),release:n(.[$a][$i].release!=null),wrong:([.[]|.[$a][$i].first_wrong|select(.)|[.index,.expected,.actual]]|hist),
  wrong_actions:([.[]|.[$a][$i].first_wrong|select(.)|.action]|hist),
  first_unresolved:([.[]|.[$a][$i].unresolved[0]|select(.)|[.index,.form,.action]]|hist),
  entry_evidence:([.[]|.[$a][$i].entry_evidence]|hist),
  advance_evidence:([.[]|.[$a][$i].advance_evidence[]]|hist)};
def changes($i):
 {kept:n(.baseline[$i].exact and .direct[$i].exact),
  gained:n((.baseline[$i].exact|not) and .direct[$i].exact),
  lost:n(.baseline[$i].exact and (.direct[$i].exact|not)),
  still_wrong:n((.baseline[$i].exact|not) and (.direct[$i].exact|not)),
  changed_error_offset:([.[]|select(.baseline[$i].first_wrong!=null and .direct[$i].first_wrong!=null)|
     [.baseline[$i].first_wrong.index,.direct[$i].first_wrong.index]]|hist)};
def stats:
 {rows:length,arms:[("baseline","direct") as $a|{arm:$a,retry:n((.[$a]|length)>1),
   first:passstats($a;0),returned:passstats($a;-1),
   exact_pairs_first:(group_by(.pair)|n(length==2 and all(.[];.[$a][0].exact))),
   exact_pairs_returned:(group_by(.pair)|n(length==2 and all(.[];.[$a][-1].exact)))}],
   first_changes:changes(0),returned_changes:changes(-1)};
{overall:stats,endings:(group_by(.ending)|map({ending:.[0].ending,counts:stats})),
 by_intent:(group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,counts:stats})),
 by_wording:(group_by([.wording,.ending,.intent])|map({wording:.[0].wording,ending:.[0].ending,intent:.[0].intent,
  returned_changes:changes(-1),first_changes:changes(0),baseline_retries:n((.baseline|length)>1),direct_retries:n((.direct|length)>1)}))}
