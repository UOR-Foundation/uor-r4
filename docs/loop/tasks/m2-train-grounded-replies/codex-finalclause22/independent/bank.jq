def key: [1,16777216+4096*.[0]+.[1]];
def hits($tape;$offsets;$pairs):
  [range(1;($offsets|length)) as $i | $offsets[$i-1] as $left |
   select($offsets[$i]==$left+1) | $tape[$left:$left+2] as $pair |
   select(any($pairs[];.==$pair)) | {offset:$left,address:($pair|key)}];
def votes($tape;$offsets;$bank):
  hits($tape;$offsets;$bank.stop) as $stop |
  hits($tape;$offsets;$bank.home) as $home |
  ($stop|map(.address)|unique) as $s |
  ($home|map(.address)|unique) as $h |
  ($s|length) as $sn | ($h|length) as $hn |
  {
    scan_start:$offsets[0],scan_end:(if ($offsets|length)==0 then null else $offsets[-1]+1 end),
    token_ids:[$offsets[]|$tape[.]],
    matched_tape_keys:(($stop+$home)|sort_by(.offset)),
    stop_matches:$s,home_matches:$h,stop_score:$sn,home_score:$hn,
    reason:(if $sn>$hn then "stop_overlap" elif $hn>$sn then "home_overlap"
      elif $sn==0 then "no_overlap" else "equal_overlap" end),
    state:(if $sn>$hn then "stop" elif $hn>$sn then "home" else "abstain" end)
  };
