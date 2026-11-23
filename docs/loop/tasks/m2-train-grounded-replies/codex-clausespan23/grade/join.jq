def need($ok; $why): if $ok then . else error($why) end;

["native","correct","neutral"] as $names |
($packet[0].cases | INDEX(.id)) as $rows |
map(INDEX(.id)) as $raw |
need(($raw | length) == ($names | length) and all($raw[]; keys == ($rows | keys)); "incomplete arm census") |
[$rows[] as $row |
 $row.id as $id |
 ([range(0; ($names | length)) | {key:$names[.],value:$raw[.][$id].arms}] | from_entries) as $arms |
 need(([$raw[] | .[$id].route] | unique | length) == 1; "form route changed on " + $id) |
 need(all(range(0; ([$arms[] | length] | max)); . as $phase |
   ([$arms[] | .[$phase] | select(. != null) | .prefix] | unique | length) == 1);
   "shared attempt changed the addressed prefix, opening, original inference, terminal policy or physical gate on " + $id) |
 need($arms.native == $arms[if $row.location == "early" then "neutral" else "correct" end];
   "forcing the same location changed its graded data on " + $id) |
 ($row | {id,location,location_pair,repeat_pair,repeat_wording,scope_wording,job_wording,owed,
   order,ending,terminal_action,ordinary_eos,ordinary_exact}) +
 {arms:($arms | map_values(map(del(.prefix))))}]
