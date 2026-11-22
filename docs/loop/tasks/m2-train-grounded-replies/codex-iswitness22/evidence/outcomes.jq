def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def stats($a):
 {arm:$a,rows:length,retried:n((.[$a]|length)>1),exact_first:n(.[$a][0].exact),exact_returned:n(.[$a][-1].exact),
 eos_first:n(.[$a][0].terminal=="eos"),eos_returned:n(.[$a][-1].terminal=="eos"),
 discarded_exact:n(.[$a][0].exact and (.[$a]|length)>1),
 exact_pairs:(group_by(.pair)|n(length==2 and all(.[];.[$a][-1].exact))),
 targets_first:([.[]|.[$a][0].targets[].resolution]|hist),
 first_outstanding:([.[]|.[$a][0]|select(.first_unresolved)|[.first_unresolved.index-.is_index,.first_unresolved.form,.first_unresolved.slot,.first_unresolved.entry,.first_unresolved.reason]]|hist),
 next_other_action:([.[]|.[$a][0]|select(.first_other!=null)|[.first_other.index-.is_index,.first_other.form,.first_other_step.action,.first_other_step.source]]|hist),
 wrong_first:([.[]|.[$a][0].first_wrong|select(.)|[.index,.expected,.actual]]|hist),
 wrong_returned:([.[]|.[$a][-1].first_wrong|select(.)|[.index,.expected,.actual]]|hist)};
def tally:[("baseline","authenticated","wrong") as $a|stats($a)];
{all:tally,endings:(group_by(.ending)|map({ending:.[0].ending,counts:tally})),
 intents:(group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,counts:tally})),
 parity:[("authenticated","wrong") as $a|{arm:$a,first_reply_diff:n(.baseline[0].reply!=.[$a][0].reply),
  returned_reply_diff:n(.baseline[-1].reply!=.[$a][-1].reply),retry_diff:n((.baseline|length)!=(.[$a]|length))}]}
