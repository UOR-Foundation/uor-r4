def source($prompt; $pieces):
  reduce range(0; $prompt | length) as $i (
    {bytes:[], boundaries:[]};
    .boundaries += [{token:$i, start:(.bytes | length)}] |
    .bytes += $pieces[$prompt[$i]]
  ) | .boundaries += [{token:($prompt | length), start:(.bytes | length)}];

def positions($source; $from; $to; $phrase):
  ($phrase | explode) as $needle |
  ($needle | length) as $width |
  range($from; $to + 1 - $width) as $byte |
  select($source.bytes[$byte:$byte + $width] == $needle) |
  $byte;

def matches($source; $from; $to; $phrase):
  ($phrase | length) as $width |
  [
    positions($source; $from; $to; $phrase) as $byte |
    {
      start: ([$source.boundaries[] | select(.start <= $byte)][-1].token),
      end: (first($source.boundaries[] | select(.start >= $byte + $width)).token)
    }
  ] |
  if length == 2 then . else error("fixture does not have two original occurrences of " + $phrase) end;

.prompt as $prompt |
(source($prompt; $pieces[0])) as $source |
($prompt | rindex([1]) + 1) as $origin |
([positions($source; $source.boundaries[$origin].start; ($source.bytes | length); $case.text)] |
    if length == 1 then .[0] else error("fixture text is absent or repeated") end) as $from |
($from + ($case.text | length)) as $to |
matches($source; $from; $to; $case.referent) as $referents |
matches($source; $from; $to; $case.relation) as $relations |
{id, wrong:{referent:$referents[0], relation:$relations[0]},
     correct:{referent:$referents[1], relation:$relations[1]}}
