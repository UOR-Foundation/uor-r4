($cut[0]|INDEX(.id)) as $l | (map(.id)|sort)==($cut[0]|map(.id)|sort) and
all(.[];. as $w|($w.gold|length) as $n| $l[.id] as $c|($w.gold|index(16))+4+$w.home.value_end-$w.home.value_start as $k|
 [$c.owed,$c.terminal_action,$c.cap,$c.gold_length,$c.eos_index,$c.first_home_period_index,$c.gold_fits_cap,
  $c.first_missing_index_if_exact_capped,$c.first_missing_token_if_exact_capped]==
 [$w.owed,$w.terminal,21,$n,$n-1,$k,$n<=21,(if $n>21 then 21 else null end),$w.gold[21]]) and
($design[0] as $d|[$d.cap,$d.rows,$d.finish_before_cap,$d.finish_at_cap,$d.longer_than_cap]==
 [21,length,(map(select((.gold|length)<21))|length),(map(select((.gold|length)==21))|length),(map(select((.gold|length)>21))|length)])
