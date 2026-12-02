def need($ok;$message): if $ok then . else error($message) end;
def text($ids): [$ids[] | $pieces[0][.]] | add | implode;
def byte_text:
  [explode[] | if .<128 then .
    elif . == 8217 then 226,128,153
    else error("unexpected non-ASCII finite fixture text") end] | implode;
def address($ids;$byte):
  reduce range(0; ($ids|length)) as $offset
      ({length:0,at:null};
       (if .length == $byte then .at = $offset else . end) |
       .length += ($pieces[0][$ids[$offset]] | length))
  | .at;

$in[0] as $probe |
input as $stock |
$stock.turns[0] as $first | $stock.turns[1] as $second |
($first.prompt_ids + $first.reply_ids + [201,55,2728,28]) as $prefix |
($prefix | length) as $start |
(($second.prompt_ids|length) - 6) as $end |
$second.prompt_ids[$start:$end] as $body |
(" " + $probe.turns[1] | byte_text) as $user |
need($stock.requested_turns==2 and ($stock.turns|length)==2 and
  $stock.completed_turns==(if $second.reply_ids[-1]==1 then 2 else 1 end) and
  $stock.protocol=="uor-r4.literal-role-dialogue/2" and
  $stock.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
  $stock.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
  $stock.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
  $first.reply_ids[-1]==1 and $first.user==$probe.turns[0] and $second.user==$probe.turns[1] and
  $second.prompt_ids[:$start]==$prefix and $second.prompt_ids[$end:]==[201,35,560,652,714,28] and
  text($body)==$user and $first.prompt_ids[11]==1634; "invalid independent stock transport") |
(if $probe.value == null then null
 else
  (" "+$probe.prefix+" "+$probe.value+".") as $literal |
  ($user | index($literal)) as $byte |
  need($byte != null; "literal declaration absent from the fixture text") |
  address($body;$byte) as $declaration |
  address($body;$byte + ((" "+$probe.prefix)|length)) as $value |
  address($body;$byte + ($literal|length) - 1) as $period |
  need($declaration != null and $value != null and $period != null
      and text($body[$declaration:$period+1])==$literal and $body[$period]==16;
      "literal declaration bytes do not end at a token boundary") |
  {declaration_start:($start+$declaration),value_start:($start+$value),value_end:($start+$period)}
 end) as $candidate |
{
   row:{id:$probe.id,role:"job",job_entry_start:11,
        prompt:$second.prompt_ids,ordinary_reply:$second.reply_ids},
   expected:($probe | del(.turns) |
     . + {current_user:[$start,$end],candidate:$candidate,
          candidate_token: (if $candidate==null then null
                            else $second.prompt_ids[$candidate.value_start] end)})
}
