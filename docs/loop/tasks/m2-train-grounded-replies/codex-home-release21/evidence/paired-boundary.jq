($raw[0]|INDEX(.id)) as $p |
[.rows|group_by(.pair_id)[]|
 (map(select(.intent=="continue"))[0]) as $two |
 (map(select(.intent=="extend"))[0]) as $three |
 $p[$two.id].baseline.passes[-1].home_release_lookup as $l |
 $p[$three.id].baseline.passes[-1].home_release_lookup as $r |
 {pair:$two.pair_id,wording:$two.wording,job:$two.job,home:$two.home,
  two_id:$two.id,three_id:$three.id,reach:[$l!=null,$r!=null],
  history_equal:(if $l!=null and $r!=null then $l.history==$r.history else null end),
  queried_rows_equal:(if $l!=null and $r!=null then ([$l.rows[]|[.tier,.form,.history,.tail,.stage]]==[$r.rows[]|[.tier,.form,.history,.tail,.stage]]) else null end),
  release_next:[ $two.arms.both.after_home_period.emitted,$three.arms.both.after_home_period.emitted ],
  exact:[ $two.arms.both.exact,$three.arms.both.exact ]}]
