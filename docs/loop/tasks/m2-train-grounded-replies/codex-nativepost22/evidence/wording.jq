def hist:group_by(.)|map({v:.[0],n:length});
def intersection($slice;$n;$r):
 if $slice==null then 0 else ([0,([$n,$r[1]]|min)-([$n-($slice|length),$r[0]]|max)]|max) end;
([$diff[0][]|.stop,.continue]|INDEX(.id)) as $spans|
map(select(.reached)|. as $row|$row.lexical.lexical_input as $x|($spans[.id] // error("missing intent spans")) as $s|
 {id,pair,intent,ending,source_range:$s.prompt_token_range,
   short_overlap:intersection($x.turn_tokens;$x.reply_start;$s.prompt_token_range),
   long_overlap:intersection($x.open_turn_tokens;$x.reply_start;$s.prompt_token_range),
   text:$s.text,short:$x.turn_tokens,long:$x.open_turn_tokens,token_forms:$x.token_forms,
   class_forms:$x.class_forms,open_forms:$x.open_forms,ordinary,promoted,effective,
   key:(.ladder.rows|map([.order,.key,.present,.output])),choice:.token,present}) as $rs|
{rows:($rs|length),readers:([$rs[]|{short_reads_edit:(.short_overlap>0),long_reads_edit:(.long_overlap>0),
    token_ids:(.token_forms|length),class_ids:(.class_forms|length),open_ids:(.open_forms|length)}]|hist),
 pairs:([$rs|group_by(.pair)[]|select(length==2)|sort_by(.intent)|
    {same_short:(.[0].short==.[1].short),same_long:(.[0].long==.[1].long),
     same_token_ids:(.[0].token_forms==.[1].token_forms),same_class_ids:(.[0].class_forms==.[1].class_forms),
     same_open_ids:(.[0].open_forms==.[1].open_forms),same_effective:(.[0].effective==.[1].effective),
     same_ladder_key:(.[0].key==.[1].key),same_choice:(.[0].choice==.[1].choice)}]|hist),
 example:($rs|group_by(.pair)|map(select(length==2))|first|map(del(.short,.long)))}
