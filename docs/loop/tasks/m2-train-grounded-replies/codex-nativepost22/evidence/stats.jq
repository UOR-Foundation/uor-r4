def hist: group_by(.)|map({v:first,n:length});
def arms: ("native","ordinary","correct","swapped");
def stats:
 [arms as $a|{arm:$a,rows:length,retries:([.[]|select((.[$a]|length)>1)]|length),
  first_exact:([.[]|select(.[$a][0].exact)]|length),returned_exact:([.[]|select(.[$a][-1].exact)]|length),
  first_wrong:([.[]|.[$a][0].first_wrong|select(.)|[.offset,.expected,.emitted]]|hist),
  returned_wrong:([.[]|.[$a][-1].first_wrong|select(.)|[.offset,.expected,.emitted]]|hist),
  first_reached:([.[]|select(.[$a][0].boundary!=null)]|length),
  first_choice:([.[]|.[$a][0]|[.at_token,.expected_at,.action,.selected.outcome,.selected.rows_present]]|hist),
  returned_choices:([.[]|.[$a][-1]|[.at_token,.expected_at]]|hist),
  returned_eos:([.[]|select(.[$a][-1].terminal=="eos")]|length),
  first_events:([.[]|.[$a][0].unresolved[]|[.index,.form,.entry]]|hist),
  first_evidence:([.[]|.[$a][0]|[.evidence,.copy]]|hist)}];
def coord:{forms,history,ahead,state,empty_read,reads,lookup_cursor,incoming_cursor};
def paircheck($arm):
 [group_by(.pair)[]|sort_by(.intent)|map(.[$arm][0])|
 {equal_coordinate:((.[0].selected|coord)==(.[1].selected|coord)),equal_forms:(.[0].selected.forms==.[1].selected.forms),
  equal_history:(.[0].selected.history==.[1].selected.history),equal_ahead:(.[0].selected.ahead==.[1].selected.ahead),
  equal_output:(.[0].at_token==.[1].at_token),both_exact:(.[0].exact and .[1].exact)}]|group_by(.)|map({value:.[0],pairs:length});
{overall:stats,by_intent:(group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,arms:stats})),
 by_wording:(group_by([.wording,.intent])|map({wording:.[0].wording,intent:.[0].intent,arms:(stats|map({arm,rows,retries,first_exact,returned_exact}))})),
 paired:[arms as $a|{arm:$a,comparisons:paircheck($a)}],
 native_vs_ordinary:(map({same_forms:(.native[0].selected.forms==.ordinary[0].selected.forms),
  same_history:(.native[0].selected.history==.ordinary[0].selected.history),same_choice:(.native[0].at_token==.ordinary[0].at_token),
  same_reply:(.native[-1].reply==.ordinary[-1].reply)})|hist)}
