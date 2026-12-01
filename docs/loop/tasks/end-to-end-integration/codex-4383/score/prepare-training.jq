# TRAIN labels only. The ordinary inference input never contains these records.
def check(v; msg): if v then . else error(msg) end;
def unique_key(k): (map(k)|unique|length)==length;
def matches_span($x;$s):
  ($s.copy_tokens.start >= 0 and $s.copy_tokens.start < $s.copy_tokens.end and
   $x.prefix[$s.copy_tokens.start:$s.copy_tokens.end] == $s.response_ids and
   ($s.response_ids|length)>0 and ($s.response_ids|first)==$s.first_id and
   any($x.candidates[]; .absolute==$s.copy_tokens.start and .id==$s.first_id));

check(($pairs|length)>0 and ($pairs|unique_key(.pair_id)) and ($inputs|unique_key(.case_id)) and
      ($truth|unique_key(.case_id)); "empty pair intake or duplicate identities")
| ($inputs|INDEX(.case_id)) as $x | ($truth|INDEX(.case_id)) as $y
| reduce ($pairs|sort_by(.pair_id)[]) as $p ({used:{}, chosen:[]};
    $p.case_ids as [$a,$b]
    | check($p.accepted==true and $a<$b and ($p.case_ids|length)==2 and
            all([$a,$b][]; . as $id | $x[$id].partition=="fit" and $x[$id].component==$p.component and
                $x[$id].passage_sha256==$p.passage_sha256 and $y[$id].prefix_u16le_sha256==$x[$id].prefix_u16le_sha256);
            "disallowed split or unbound pair")
    | if .used[$a] or .used[$b] then . else
      $y[$a].source as $sa | $y[$b].source as $sb
      | check($sa.copy_tokens.start!=$sb.copy_tokens.start and matches_span($x[$a];$sa) and matches_span($x[$b];$sb)
              and matches_span($x[$a];$sb) and matches_span($x[$b];$sa);
              "partner address does not identify partner's exact reference IDs on both prompts")
      | .used[$a]=true | .used[$b]=true
      | .chosen += [{pair_id:$p.pair_id,
          a:{case_id:$a,source:{prefix_index:$sa.copy_tokens.start,token_id:$sa.first_id}},
          b:{case_id:$b,source:{prefix_index:$sb.copy_tokens.start,token_id:$sb.first_id}}}]
      end)
| .chosen[]
