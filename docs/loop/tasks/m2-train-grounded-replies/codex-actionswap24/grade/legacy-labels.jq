group_by(.pair)|map(. as $pair|$pair[] as $w|($pair[]|select(.id!=$w.id)) as $q|
 first(range(0;([$w.gold,$q.gold]|map(length)|max)) as $k|select($w.gold[$k]!=$q.gold[$k])|$k) as $k|
 {id:$w.id,counterpart_id:$q.id,pair:$w.pair,terminal_action:$w.terminal,counterpart_action:$q.terminal,owed:$w.owed,
  shared_stem:$w.gold[:$k],divergence_index:$k,expected_token:$w.gold[$k],counterpart_token:$q.gold[$k],expected_suffix:$w.gold[$k:],counterpart_suffix:$q.gold[$k:]})
