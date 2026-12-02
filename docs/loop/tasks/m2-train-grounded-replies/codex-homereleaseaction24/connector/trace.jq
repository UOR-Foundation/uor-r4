# Inputs are the sealed reference array and the ordinary client's raw JSONL.
# The codec is used only to render token pieces in the retained observations.
def word($id):
  if $id == null or $id == 4294967295 then null
  else $vocab[0][$id | tostring] | if . == null then null else gsub("Ġ";" ") end
  end;
def checked($ok; $message): if $ok then . else error($message) end;
def address($value): if $value == null or $value == 4294967295 then null else $value end;
def entry($fields):
  if $fields == null then null
  elif $fields[0] == 0 then {kind:"ladder"}
  elif $fields[0] == 1 then {kind:"token", token:$fields[4]}
  elif $fields[0] == 2 then
    {kind:"pointer",back:$fields[1],ahead:$fields[2],wide:($fields[3]==1),before:$fields[4]}
  elif $fields[0] == 3 then {kind:"next"}
  elif $fields[0] == 4 then {kind:"copy"}
  elif $fields[0] == 5 then {kind:"prior_opening"}
  else error("unrecognized entry") end;
def source($p; $addr; $job; $q; $phase):
  address($addr) as $a |
  if $a == null then null else
    {address:$a, id:$p[$a], word:word($p[$a]),
     preceding:$p[$a-1], preceding_word:word($p[$a-1]),
     zone:(if $a == $job then "fact_job"
           elif $a == $job+1 then "fact_is"
           elif $a >= $q.start and $a < $q.end then "question"
           elif $a < $phase then "earlier_turn"
           elif $a >= ($p|length) then "generated"
           else "other_current_user" end)}
  end;
def through_period($r; $p; $phase):
  ($r.expected | index($period)) as $end |
  $r.expected[1:$end+1] as $fact |
  [range($phase; $p|length) as $a | select($p[$a:$a+($fact|length)]==$fact) | $a] |
  if length==1 then .[0] else error("could not identify unique original job assertion for "+$r.id) end;
def step($p; $job; $q; $phase; $offset):
  .words as $w | ($w[21] | address(.)) as $used |
  ($w[22]) as $token |
  . as $s |
  {offset:$offset, id:$token, word:word($token),
   row_kind:$w[0], form_index:$w[1], form:$w[2], empty_pass:$w[3], empty_row:$w[4],
   tail:$w[5], history:$w[6:14], cursor:source($p;$w[14];$job;$q;$phase),
   ahead:address($w[15]), used:source($p;$used;$job;$q;$phase), winner:entry($w[16:21]),
   held:($s.held_before_agreement |
     if . == null then null else
     {entry:entry(.entry),id:.token,word:word(.token),source:source($p;.source;$job;$q;$phase)} end),
   proposal:$s.before_cursor, agreement:$s.agreement, cursor_event:$s.ordinary_cursor,
   ladder:{id:$s.ladder.token,word:word($s.ladder.token),copy:$s.ladder.copy},
   winning_row:[($s.held_rows // [])[] | select(.form == $w[2] and
                  ((.branch == "own") == ($w[0] == 0)) and (.empty == ($w[4]==1)) and .tail == $w[5]) |
                  {branch,form,tail,empty,slots}],
   fact_candidates:[($s.held_rows // [])[] as $row |
     $row.slots[] | select(.source == $job+1 and .token==$p[$job+1]) |
     {branch:$row.branch,form:$row.form,tail:$row.tail,empty:$row.empty,slot,
      kind:entry(.entry).kind,right,wrong,token,source}]}
  | checked($used==null or $p[$used]==$token; "selected token and source differ in first three steps");
def attempt($p; $job; $q; $phase):
  . as $steps |
  if $steps == null then null else
    [range(0;[3,($steps|length)]|min) as $offset |
     $steps[$offset] | step($p;$job;$q;$phase;$offset)]
  end;
def observe($r):
  . as $observed |
  checked($observed.exit==0 and ($observed.record.turns|length)==2;
          "expected two ordinary turns for "+$r.id) |
  $observed.record.turns[1] as $turn |
  $turn.prompt_ids as $p |
  $turn.question_reader_trace as $t |
  ($t.role_acquisition.question // {start:($p|length)-9,end:($p|length)-1}) as $q |
  (($p|length) - ($r.second_suffix|length)) as $phase |
  through_period($r;$p;$phase) as $job |
  (($r.pair | split("-")) | del(.[2]) | join("-")) as $match |
  {id:$r.id, pair:$r.pair, order_match:($match+"/"+$r.completion), order:$r.order,
   fact:$r.fact, completion:$r.completion, wording:$r.wording,
   original_job:source($p;$job;$job;$q;$phase), original_is:source($p;$job+1;$job;$q;$phase),
   question_ids:$p[$q.start:$q.end], first_user:$observed.record.turns[0].user,
   earlier_reply_ids:$observed.record.turns[0].reply_ids,
   selected_forms:$t.forms, native_forms:$t.native_forms, role:$t.role_acquisition,
   first:($t.first|attempt($p;$job;$q;$phase)), retry:($t.retry|attempt($p;$job;$q;$phase))};
($ref[0] | map({key:.id,value:.}) | from_entries) as $by_id |
inputs as $row | $row | observe($by_id[$row.id])
