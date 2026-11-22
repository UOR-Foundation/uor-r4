def pairs:
  . as $tokens | [range(0; ($tokens | length)-1) as $i | $tokens[$i:($i+2)]] | unique_by(join(":"));
def diff($other): map(. as $key | select(any($other[]; .[0] == $key[0] and .[1] == $key[1]) | not));
($dispatch[0].rows | map({key:.id,value:.prompt}) | from_entries) as $prompts
| . as $diffs
| ([ .[] | .history_tokens as $history | .stop,.continue
    | . as $span | $prompts[$span.id] as $prompt
    | $span.prompt_token_range as [$start,$end]
    | if $prompt[$start:$end] != $span.token_ids or
         $prompt[$history:$history+4] != [201,55,2728,28] or
         $prompt[-6:] != [201,35,560,652,714,28] or
         $start < $history+4 or $end > ($prompt | length)-6
      then error("historical role/span token disagreement")
      else (($prompt[$history+4:$start] | pairs) + ($prompt[$end:-6] | pairs))
      end
  ] | add | unique_by(join(":"))) as $background
| ([$diffs[].stop.token_ids | pairs] | add | unique_by(join(":"))) as $stop
| ([$diffs[].continue.token_ids | pairs] | add | unique_by(join(":"))) as $home
| {stop: ($stop | diff($home + $background)), home: ($home | diff($stop + $background))}
