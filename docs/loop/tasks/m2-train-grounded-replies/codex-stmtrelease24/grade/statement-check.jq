def need($q;$m):if $q then . else error($m) end;
def ix: .rows|INDEX(.id);
($base[0]|ix) as $b|($candidate[0]|ix) as $c|($oracle[0]|ix) as $o|($control[0]|ix) as $w|
($good[0]|ix) as $g|($bad[0]|ix) as $d|
[.rows[]|select(.reached)|.id as $id|$b[$id] as $bt|$c[$id] as $ct|
 need(all([$bt,$ct,$o[$id],$w[$id]][];.role==$bt.role and .reader.role==$bt.role and .reader.evidence.question==$bt.reader.evidence.question);
       "requested role or evidence changed "+$id)|
 need($bt.span==(if $bt.role==null then null else $bt.reader[$bt.role] end) and
      $ct.span==(if $ct.role==null then null else $ct.reader[$ct.role] end) and
      $o[$id].span==(if $bt.role==null then null else $g[$id][$bt.role] end) and
      $w[$id].span==(if $bt.role==null then null else $d[$id][$bt.role] end);
      "incorrect arm operand "+$id)|
 need(all([$ct,$o[$id],$w[$id]][];if .span==$bt.span then
      .passes==$bt.passes and .reply==$bt.reply and .terminal==$bt.terminal else true end);
      "unchanged operand produced different writer trajectory "+$id)|
 {id:$id,role:$bt.role,identical_role_evidence:true,baseline:$bt.span,candidate:$ct.span,
  same_span:($ct.span==$bt.span),unchanged_writer_when_same:true}]
