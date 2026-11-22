def hist: group_by(.)|map({value:.[0],count:length});
def short($arm):
 .[$arm][-1] as $p|{scores:[$p.vote.stop,$p.vote.home],written:$p.vote.written,winner:$p.vote.winner,
 first_wrong:$p.first_wrong,exact:$p.exact,source_period:$p.release.source,lookup_index:$p.boundary};
def comp($arm):
 [group_by(.pair)[]|sort_by(.intent)|[.[1],.[0]]|map(.[$arm][-1].vote.winner)]|hist;
def side($a):
 {n:length,positive_stop:map(select(.[$a][-1].vote.written=="stop"))|length,
 exact:map(select(.[$a][-1].exact))|length,
 states:(map([.[$a][-1].vote.written,.[$a][-1].vote.used,.[$a][-1].vote.winner])|hist)};
{examples:(group_by(.wording)|map(sort_by(.pair,.id)|group_by(.pair)|first|sort_by(.intent)|
  map({id,pair,wording,intent,ending,subgroup:.annotation.subgroup,clause_text:.annotation.clause_text,whole:short("whole"),clause:short("clause")}))),
 by_subgroup_intent:(group_by([.annotation.subgroup,.intent])|map({subgroup:first.annotation.subgroup,intent:first.intent,whole:side("whole"),clause:side("clause")})),
 contrasts:(group_by(.wording)|map({wording:first.wording,whole:comp("whole"),clause:comp("clause")}))}
