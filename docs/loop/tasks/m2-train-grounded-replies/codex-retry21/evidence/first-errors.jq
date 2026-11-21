($s[0].rows|INDEX(.id)) as $sel |
[.rows[] | select(.reached) | . as $r | $sel[.id] as $t |
 {intent,wording,before:(.correct | {first,expected_piece,actual_piece}),
  after:($t.correct | {first,expected_piece,actual_piece})}] |
group_by([.wording,.intent,.before.expected_piece,.before.actual_piece,.after.expected_piece,.after.actual_piece]) |
map({wording:.[0].wording,intent:.[0].intent,n:length,
 blanket:(.[0].before|del(.first)),selective:(.[0].after|del(.first)),
 offset_pairs:(map([.before.first,.after.first]) | group_by(.)|map({offsets:.[0],n:length}))})
