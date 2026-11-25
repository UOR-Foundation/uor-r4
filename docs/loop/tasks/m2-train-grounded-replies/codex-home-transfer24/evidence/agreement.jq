def fields($r):
 {exact:$r.returned.literal_exact,physical:$r.returned.original_address_exact,steps:($r.pass_steps|add),retries:$r.retries,
  at:$r.returned.first_wrong_token.offset,want:$r.returned.first_wrong_token.expected.id,got:$r.returned.first_wrong_token.observed.id,
  f_at:$r.first.first_wrong_token.offset,f_want:$r.first.first_wrong_token.expected.id,f_got:$r.first.first_wrong_token.observed.id};
($rec[0]|INDEX(.id+" "+.arm)) as $all |
[.[] as $row| $row.arms |to_entries[]|.key as $arm|$all[$row.id+" "+$arm] as $v|
 {id:$row.id,arm:$arm,independent:{exact:$v.exact,physical:$v.address_exact,steps:$v.steps,retries:$v.retries,at:$v.first.at,want:$v.first.want,got:$v.first.got,
          f_at:$v.first_pass.at,f_want:$v.first_pass.want,f_got:$v.first_pass.got},graded:fields(.value)}]
