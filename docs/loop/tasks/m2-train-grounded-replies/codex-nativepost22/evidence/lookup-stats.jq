def hist:group_by(.)|map({v:first,n:length});
{n:length,reached:([.[]|select(.reached)]|length),
 forms:([.[]|select(.reached)|[.ordinary,.effective]]|hist),
 choices:([.[]|[.intent,.expected,.token,.ladder.winner,.selected,.present,.downstream,.terminal,.exact]]|hist),
 ladder_rows:([.[]|select(.reached)|.ladder.rows]|hist),
 pairs:([group_by(.pair)[]|sort_by(.intent)|{
   reached:(.[0].reached and .[1].reached),
   same_ordinary:(.[0].ordinary==.[1].ordinary),same_effective:(.[0].effective==.[1].effective),
   same_window:(.[0].window==.[1].window),same_ladder:(.[0].ladder==.[1].ladder),
   same_lexical:(.[0].lexical==.[1].lexical),same_choice:(.[0].token==.[1].token)}]|hist)}
