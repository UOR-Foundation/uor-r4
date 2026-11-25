def gate($name; $ok): if $ok then true else error($name) end;
def words($c): [$c.turns[]|[.prompt_ids,.reply_ids,.stop,
  (.question_reader_trace.first|map(.words)),(.question_reader_trace.retry|if .==null then null else map(.words) end)]];
def ph($t; $p): $t.question_reader_trace[$p];
def events($t;$p;$key): [ph($t;$p)[]?|.[$key]|select(.!=null)];
def part($c): $c.turns[1];
def checked($c;$p;$v;$a;$ref):
  part($c) as $t | ph($t;$p) as $s |
  events($t;$p;"repeat_value_entry") as $entry | events($t;$p;"third_release_action") as $release |
  (($c.turns[0].prompt_ids|length)+($c.turns[0].reply_ids|length)) as $base |
  ($base+$ref.units[2].source_start) as $job | ($base+$ref.units[2].source_period) as $period |
  ($base+$ref.units[1].source_start) as $rival | ($ref.units[2].output_start+($ref.units[2].opener|length)) as $at |
  ($at+$period-$job+1) as $boundary |
  if $action=="stop" then
    gate("inapplicable entry or release fired";($entry|length)==0 and ($release|length)==0)
  elif $s==null then true else
    $entry[0] as $e | $release[0] as $r |
    gate("repeat value observation";($entry|length)==1 and $e.output==$at and $e.original.source==$job
        and $e.original.period==$period and $e.rival.source==$rival
        and $e.candidate.source!=$job and $e.candidate.token==$t.prompt_ids[$job]) and
    (if $v=="original" then
       gate("genuine source handoff";$e.decision=="selected" and $e.proposed.source==$job
         and $s[$at].words[21]==$job and $s[$at].words[22]==$t.prompt_ids[$job]) and
       gate("source before actual third release";
         ([$s[$at:$boundary][].words[21]] == [range($job;$period+1)]) and
         ([$s[$at:$boundary][].words[22]] == $t.prompt_ids[$job:$period+1])) and
       gate("release must match actual physical period on positive modes";
         if $a=="native" then true else ($release|length)==1 and $r.decision=="selected" and
           $r.release.origin.source==$job and $r.release.origin.period==$period and $r.output==$boundary and
           (if $a=="stop" then $s[$boundary].words[22]==1 and ($s|length)==($boundary+1)
            else $s[$boundary].words[22]==$ref.units[1].opener[0] and
              $s[$boundary].words[21]==($t.prompt_ids|length)+$ref.units[1].output_start end) end)
     elif $v=="rival" then
       gate("refused equal-ID wrong-role occurrence";$rival!=$job and $e.decision=="refused"
         and $e.proposed.source==$rival and $e.proposed.token==$t.prompt_ids[$job]
         and $t.prompt_ids[$rival]==$t.prompt_ids[$job] and ($release|length)==0)
     else gate("native preserves enrolled opportunity";($release|length)==0) end)
  end;
[inputs|{key:(input_filename|split("/")|last|sub("\\.trace\\.json$";"")),value:.}]|from_entries as $cells |
$reference[0] as $ref |
{pass:(gate("nine arms";($cells|length)==9) and
       gate("nominal signed trace";words($cells["native-native"])==words($signed[0])) and
       all(["native","original","rival"][] as $v|["native","stop","home"][] as $a|[$v,$a];
           . as [$v,$a] | $cells[$v+"-"+$a] as $c |
           (($c.turns[0].reply_ids==$signed[0].turns[0].reply_ids) and
           (if $v!="original" or $action=="stop" then words($c)==words($signed[0]) else true end) and
           all(["first","retry"][]; . as $p|checked($c;$p;$v;$a;$ref))))),
  positive:(if $action=="repeat" then 1 else 0 end),ref:$ref.id}
