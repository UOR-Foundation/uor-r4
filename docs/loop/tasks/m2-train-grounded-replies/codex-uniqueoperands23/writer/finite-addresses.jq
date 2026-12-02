def source($prompt; $pieces):
  reduce range(0; $prompt | length) as $i (
    {bytes:[], boundaries:[]};
    .boundaries += [(.bytes | length)] |
    .bytes += $pieces[$prompt[$i]]
  ) | .boundaries += [(.bytes | length)];

def positions($bytes; $from; $to; $text):
  ($text | explode) as $needle |
  ($needle | length) as $width |
  range($from; $to + 1 - $width) as $byte |
  select($bytes[$byte:$byte + $width] == $needle) |
  $byte;

def exact_span($source; $prompt; $origin; $start; $end):
  ($source.boundaries | to_entries) as $bounds |
  ([$bounds[] | select(.value <= $start)][-1]) as $first |
  (first($bounds[] | select(.value >= $end))) as $past |
  {byte_start:($start - $origin), byte_end:($end - $origin),
   token_start:$first.key, token_end:$past.key,
   byte_first_in_token:($start - $first.value),
   byte_end_in_last_token:($end - $source.boundaries[$past.key-1]),
   token_ids:$prompt[$first.key:$past.key]};

def fields($source; $prompt; $origin; $from; $to; $literals; $referent):
  [
    $literals[] as $literal |
    positions($source.bytes; $from; $to; $literal) as $byte |
    {span:exact_span($source; $prompt; $origin; $byte; $byte + ($literal | length)),
     value:(if $referent then "opening"
            elif ($literal | startswith("at ") or startswith("no ")) then "at_least"
            else "exactly" end)}
  ] | sort_by(.span.byte_start, .span.byte_end);

.prompt as $prompt |
(source($prompt; $pieces[0])) as $source |
($prompt | rindex([1]) + 1) as $prefix |
if $prompt[$prefix:$prefix+4] == [201,55,2728,28] and $prompt[-5:] == [35,560,652,714,28]
then . else error("fixture protocol markers differ") end |
$source.boundaries[$prefix+4] as $origin |
([positions($source.bytes; $origin; ($source.bytes | length); $case.qualifier)] |
    if length == 1 then .[0] else error("fixture qualifier is absent or repeated") end) as $from |
($from + ($case.qualifier | length)) as $to |
exact_span($source; $prompt; $origin; $from; $to) as $qualifier |
{id, qualifier:$qualifier,
 referents:fields($source; $prompt; $origin; $from; $to; $case.referents; true),
 relations:fields($source; $prompt; $origin; $from; $to; $case.relations; false)}
