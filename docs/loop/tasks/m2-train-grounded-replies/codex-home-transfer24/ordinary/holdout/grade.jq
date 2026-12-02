def first_error($expected;$actual):
  [range(0; ([($expected|length),($actual|length)] | max))] as $idx
  | first($idx[] as $i | select($expected[$i]!=$actual[$i]) | {offset:$i,expected:$expected[$i],actual:$actual[$i]}) // null;
def grade($row;$run):
  ($run.record.turns // []) as $t | ($t[1] // {}) as $turn | ($turn.reply_ids // []) as $ids
  | ($row.expected) as $expected
  | ($run.exit==0 and ($t|length)==2) as $reached
  | (if $reached then first_error($expected;$ids) else null end) as $wrong
  | {reached:$reached, stop:($turn.stop//"unreached"), exit:$run.exit,
     exact:($reached and $ids==$expected and $turn.stop=="eos"),
     first:(if $reached|not then {offset:0,expected:$expected[0],actual:null,reason:"unreached"}
            elif $wrong!=null then $wrong
            elif $turn.stop!="eos" then {offset:($expected|length),expected:null,actual:null,reason:"termination"}
            else null end),
     reply:$ids,text:($turn.reply_text//""),first_reply:($t[0].reply_ids//[]),
     genuine_eos:($t[0].stop=="eos"),steps:($ids|length)};
def score($refs;$a;$b):
  ($a|INDEX(.id)) as $base | ($b|INDEX(.id)) as $changed |
  if ([$base,$changed] | any(.[]; (keys|sort)!=($refs|map(.id)|sort))) or
     ([$a,$b,$refs]|any(.[]; (length!=(map(.id)|unique|length)))) then error("coverage mismatch") else . end |
  [$refs[] as $r | grade($r;$base[$r.id]) as $old | grade($r;$changed[$r.id]) as $new
   | ($old.exact==false and $new.exact==false) as $bad
   | {id:$r.id,pair:$r.pair,role:$r.role,wording:$r.wording,order:$r.order,swapped:$r.swapped,expected:$r.expected,
      stock:$old,candidate:$new,same_history:($old.first_reply==$new.first_reply),
      movement:(if $old.exact and $new.exact then "kept exact" elif $old.exact then "regressed" elif $new.exact then "became exact"
                elif $new.first.offset>$old.first.offset then "later" elif $new.first.offset<$old.first.offset then "earlier" else "same" end)}];
score($reference[0];$stock;$candidate)
