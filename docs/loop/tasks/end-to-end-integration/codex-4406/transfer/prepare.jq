def check($ok; $message): if $ok then . else error($message) end;
def by_id($rows): $rows | map({key:(.id|tostring), value:.}) | from_entries;
def tape($cohort; $p; $t):
  reduce ($t[] | select(.cohort == $cohort)) as $row
    ({prefix_ids:{}, blind:[], aligned:[], swapped:[], boundaries:[]};
     reduce (["original","exchanged"][]) as $key (.;
       ($row[$key]) as $target |
       check((($target|length)>=2 and ($target|length)<=8 and $target[-1]==1)
             and all($target[:-1][]; .>=2 and .<4096); "invalid EOS-terminated target") |
       reduce range($target|length) as $offset (.;
         ($p[($row.id|tostring)].prefix + $target[:$offset]) as $prefix |
         ($prefix|tojson) as $prefix_key |
         (.prefix_ids[$prefix_key] // (.blind|length)) as $id |
         if .prefix_ids[$prefix_key] == null then
           .prefix_ids[$prefix_key]=$id | .blind += [{id:$id,prefix:$prefix}]
         else . end |
         (if $key=="original" then "aligned" else "swapped" end) as $assignment |
         .[$assignment] += [{id:$id,target:$target[$offset]}] |
         .boundaries += [{source_id:$row.source_id, evaluation_id:$row.id,
                          assignment:$assignment, offset:$offset, target:$target[$offset], request:$id}])));

$projection[0] as $projection |
$truth[0] as $truth |
check($projection.schema=="uor-r4.4402-natural-prefixes/1" and
      $truth.schema=="uor-r4.4406-answer-fit-truth/1" and
      $truth.projection_sha256==$projection_sha; "unbound evaluation packet") |
by_id($projection.rows) as $p |
($truth.rows | map(select(.cohort=="fit"))) as $fit |
($truth.rows | map(select(.cohort=="paraphrase"))) as $held |
check(($fit|map(.source_id))==[4,5,8,9] and
      ($held|map(.source_id))==[4,5,8,9]; "wrong paired roster") |
check(all(range(4);
  . as $i | ($fit[$i]|{source_id,pair,original,exchanged}) ==
    ($held[$i]|{source_id,pair,original,exchanged}) and
    $fit[$i].prefix_u16le_sha256 != $held[$i].prefix_u16le_sha256);
  "a held question changed its complete target or failed to change the prefix") |
tape("fit"; $p; $truth.rows) as $train |
tape("paraphrase"; $p; $truth.rows) as $held_tape |
check($train.blind==$train_blind and $train.aligned==$train_aligned and
      $train.swapped==$train_swapped; "rederived train tape differs from sealed training tape") |
check(($held_tape.blind|length)==40 and ($held_tape.aligned|length)==22 and
      ($held_tape.swapped|length)==22; "unexpected held tape census") |
check(all($held_tape.blind[]; $train.prefix_ids[(.prefix|tojson)] == null);
  "held prefix collides exactly with a training prefix") |
{blind:$held_tape.blind,aligned:$held_tape.aligned,swapped:$held_tape.swapped,
 joins:[range($train.boundaries|length) as $i |
   $train.boundaries[$i] as $a | $held_tape.boundaries[$i] as $b |
   check(($a|del(.evaluation_id,.request))==($b|del(.evaluation_id,.request));
         "boundary join changed its source, assignment, offset or target") |
   $a | del(.evaluation_id,.request) |
   .+{fit_evaluation_id:$a.evaluation_id,fit_request:$a.request,
      held_evaluation_id:$b.evaluation_id,held_request:$b.request}]}
