def arms:"whole","clause","disabled","correct","swapped";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],count:length});
def mismatch:if .first_wrong then [.first_wrong.offset,.first_wrong.expected,.first_wrong.emitted] else null end;
def goodrow($a):
 .[$a][-1] as $p|$p.boundary!=null and $p.vote.winner==(if .intent=="stop" then 1223 else 1553 end) and $p.vote.token==$p.expected_at;
def metrics:
 [arms as $a|{arm:$a,n:length,reach:n(.[$a][0].boundary!=null),retries:n((.[$a]|length)>1),
 first_exact:n(.[$a][0].exact),returned_exact:n(.[$a][-1].exact),right_row:n(goodrow($a)),eos:n(.[$a][-1].terminal=="eos"),
 states_first:(map(.[$a][0].vote.written)|hist),states:(map(.[$a][-1].vote.written)|hist),
 used:(map(.[$a][-1].vote.used)|hist),positive_stop:n(.[$a][-1].vote.written=="stop"),
 true_positive_stop:n(.intent=="stop" and .[$a][-1].vote.written=="stop"),
 false_positive_stop:n(.intent=="continue" and .[$a][-1].vote.written=="stop"),
 exact_abstained_stops:n(.intent=="stop" and .[$a][-1].exact and .[$a][-1].vote.written=="abstain"),
 first_wrong:(map(.[$a][0]|mismatch)|map(select(.!=null))|hist),returned_wrong:(map(.[$a][-1]|mismatch)|map(select(.!=null))|hist),
 relative_wrong:(map(.[$a][-1]|select(.first_wrong!=null)|[.first_wrong.offset-.boundary,.first_wrong.expected,.first_wrong.emitted])|hist)}];
def pairmetrics:
 [arms as $a|[group_by(.pair)[]|sort_by(.intent)|[.[1],.[0]]|
 {rows:map(.[$a][-1].vote.winner),states:map(.[$a][-1].vote.written),both_exact:all(.[];.[$a][-1].exact),
  reached:all(.[];.[$a][-1].boundary!=null)}] as $p|
 {arm:$a,pairs:($p|length),any:($p|n(.reached and .rows[0]!=null and .rows[1]!=null and .rows[0]!=.rows[1])),
 desired:($p|n(.rows==[1223,1553])),reverse:($p|n(.rows==[1553,1223])),
 explicit_both:($p|n(.rows==[1223,1553] and .states==["stop","home"])),both_exact:($p|n(.both_exact)),
 stop_then_continue_rows:($p|map(.rows)|hist),stop_then_continue_states:($p|map(.states)|hist)}];
def change:
 map(.whole[-1] as $old|.clause[-1] as $new|
 if $old.exact and $new.exact then "both exact" elif $old.exact then "regressed" elif $new.exact then "recovered"
 elif $old.first_wrong.offset<$new.first_wrong.offset then "later" elif $old.first_wrong.offset>$new.first_wrong.offset then "earlier"
 elif ($old|mismatch)==($new|mismatch) then "same error" else "different error same offset" end)|hist;
def report:{metrics:metrics,pairs:pairmetrics,movement:change};
{overall:report,subgroups:(group_by(.annotation.negated_home_pair)|map({negated_home_pair:first.annotation.negated_home_pair}+report)),
 intent_by_ending:(group_by([.ending,.intent])|map({ending:first.ending,intent:first.intent,metrics:metrics,movement:change})),
 wordings:(group_by(.wording)|map({wording:first.wording,negated_home_pair:first.annotation.negated_home_pair,
  arms:[("whole","clause") as $a|{arm:$a,by_intent:(group_by(.intent)|map({intent:first.intent,
    text:first.annotation.clause_text,votes:(map([.[$a][-1].vote.stop,.[$a][-1].vote.home,.[$a][-1].vote.written])|hist),
    exact:n(.[$a][-1].exact)}))}],pairs:(pairmetrics|map(select(.arm=="whole" or .arm=="clause")))}))}
