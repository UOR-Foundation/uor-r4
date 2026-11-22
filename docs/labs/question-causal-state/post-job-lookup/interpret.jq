def source_record($context; $source):
  if $source == null then null
  else
    {address:$source, token:$context[$source], turn:(
      [range(0; $source+1) as $i |
       if $context[$i:$i+3] == [55,2728,28] then "user"
       elif $context[$i:$i+5] == [35,560,652,714,28] then "assistant"
       else empty end][-1] // "before_role_marker"
    )}
  end;
def copy_address($start):
  . as $w | ($w|length) as $n |
  if $n < 3 then null
  else [range(1; $n-1) as $i | select($w[$i-1] == $w[-2] and $w[$i] == $w[-1]) | $start+$i+1][-1]
  end;
def read_record($prompt; $reply):
  . as $read |
  ($prompt+$reply[:$read.index]) as $context |
  {index, emitted_token, proposal_token, winner:.selector.winner,
   witness:.proposal_source_witness, proposal_source:source_record($context; .proposal_source),
   emitted_source:source_record($context; .emitted_step.source), action:.emitted_step.action,
   history:.selector.history, tail:.selector.ahead,
   ladder:(if .ladder == null then null else
      .ladder | (.window | copy_address(($context|length)-(.|length))) as $address |
      {winner, token, copy_token, output_order, trust_order, copy_source:source_record($context; $address),
       rows: [.rows[] | select(.present)]}
     end)};
($nothing[0]|INDEX(.id)) as $n | ($home[0]|INDEX(.id)) as $h |
map(. as $g | (if .intent=="continue" then $h[.id] else $n[.id] end) as $r |
    {id,pair,wording,intent,
     passes:[$r.baseline.passes | to_entries[] |
             .key as $pass_index | .value | .reply as $reply |
             {pass_index:$pass_index,empty:.empty_read,discarded,
              opening: [.opening_reads[] | read_record($r.prompt; $reply)],
              boundary: (if .post_job==null then null else (.post_job | read_record($r.prompt; $reply)) end)}
     ]}) |
if length==128 and all(.[]; . as $r | all(.passes[];
    all((.opening[], .boundary); .!=null and
        (.emitted_source==null or .emitted_source.token==.emitted_token) and
        (.proposal_source==null or .proposal_source.token==.proposal_token) and
        (.ladder==null or .ladder.copy_source.token==.ladder.copy_token))))
then . else error("incomplete rows or inconsistent source tokens") end
