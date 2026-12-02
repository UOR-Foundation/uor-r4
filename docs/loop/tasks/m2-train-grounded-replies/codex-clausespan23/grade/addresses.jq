def need($ok; $why): if $ok then . else error($why) end;

def trim_ascii:
  . as $bytes |
  [range(0; length) | select($bytes[.] != 32)] as $visible |
  if ($visible | length) == 0 then null else [$visible[0], $visible[-1]+1] end;

def positions($row):
  $row.current_user as [$lo, $hi] |
  reduce range($lo; $hi) as $i ({offset:0, pieces:[]};
    .offset as $base |
    $pieces[0][$row.prompt[$i]] as $token |
    need(($token | type) == "array" and ($token | length) > 0 and
      all($token[]; . >= 32 and . < 127); "unknown or non-ASCII token piece: " + $row.id) |
    ($token | trim_ascii) as $visible |
    .pieces += [{index:$i, id:$row.prompt[$i], base:$base, bytes:$token,
      visible:(if $visible == null then null else [$base+$visible[0],$base+$visible[1]] end)}] |
    .offset += ($token | length)) | .pieces;

def span($row; $positions; $body; $wanted):
  ($wanted | rtrimstr(".")) as $text |
  ($body | split($wanted)) as $parts |
  need(($parts | length) == 2 and ($parts[0] | endswith(". ")) and
    ($parts[1] | startswith(" ")); "clause is not unique or sentence-delimited: " + $row.id) |
  ($parts[0] | length) as $a |
  ($a + ($text | length)) as $b |
  [$positions[] | select(.visible != null and .visible[0] >= $a and .visible[1] <= $b) | .index] as $offsets |
  [$offsets[0], ($offsets[-1]+1)] as [$lo, $hi] |
  need(($offsets | length) > 0 and $row.prompt[$hi] == 16 and
    ([$positions[] | select(.index >= $lo and .index < $hi) | .bytes] | add | implode | ltrimstr(" ")) == $text;
    "clause has a partial-token boundary or no separate period: " + $row.id) |
  {start:$lo, end:$hi, text:$text, token_ids:$row.prompt[$lo:$hi],
   section_start:([$positions[] | select(.index < $lo and .visible != null) | .index][-1]+1),
   receipt:{current_user_start:$row.current_user[0],current_user_end:$row.current_user[1],
     byte_start:$a,byte_end:$b,token_offsets:$offsets,status:"selected"}};

[.cases[] as $row |
  positions($row) as $positions |
  ([$positions[].bytes] | add | implode) as $body |
  need($body == (" " + $row.current_user_text); "decoded current user differs: " + $row.id) |
  span($row; $positions; $body; $row.repeat_clause) as $correct |
  span($row; $positions; $body; $row.neutral_clause) as $neutral |
  (if $row.location == "early" then $neutral else $correct end) as $native |
  need($native.text == ($row.legacy_clause | rtrimstr(".")) and
    (if $row.location == "early" then $correct.end+1 == $neutral.section_start
     else $neutral.end+1 == $correct.section_start end); "wrong independent clause order: " + $row.id) |
  $row + {address:{native:$native,correct:$correct,neutral:$neutral}}] as $rows |
need(all($rows | group_by(.location_pair)[];
  sort_by(.location) as [$early,$late] |
  [$early.location,$late.location] == ["early","late"] and
  [$early.order,$early.bounds,$early.roles,$early.gold,$early.owed,$early.current_user,
   $early.address.correct.token_ids,$early.address.neutral.token_ids] ==
  [$late.order,$late.bounds,$late.roles,$late.gold,$late.owed,$late.current_user,
   $late.address.correct.token_ids,$late.address.neutral.token_ids] and
  $early.prompt[:$early.address.correct.section_start] == $late.prompt[:$late.address.neutral.section_start] and
  $early.prompt[($early.address.neutral.end+1):] == $late.prompt[($late.address.correct.end+1):]);
  "paired placement did more than swap the two complete clauses") |
if $validate then
  ($strict[0].rows | map(.id)) as $order |
  ($rows | INDEX(.id)) as $by_id |
  need(($order | length) == ($rows | length) and
    ($order | sort) == ($by_id | keys) and
    all($strict[0].rows[]; .prompt == $by_id[.id].prompt) and
    $correct == [$order[] as $id | $by_id[$id].address.correct | {id:$id,start,end}] and
    $neutral == [$order[] as $id | $by_id[$id].address.neutral | {id:$id,start,end}];
    "the submitted address-only packets disagree with the independently recovered endpoints")
else . end |
.cases = $rows
