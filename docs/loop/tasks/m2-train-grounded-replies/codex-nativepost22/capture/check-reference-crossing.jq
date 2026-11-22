def verify($valid; $message):
  if $valid then . else error($message) end;

group_by(.pair) |
verify(length == 128; "reference pair count") |
map(
  verify(length == 2; "reference pair cardinality") |
  sort_by(.intent) |
  .[0] as $continue | .[1] as $stop |
  verify($continue.intent == "continue" and $stop.intent == "stop"; "reference intents") |
  verify(
    $stop.prefix == ($stop.job + $stop.home + $stop.job) and
    $stop.job[-1] == 16 and
    $continue.prefix == $stop.prefix and
    $continue.job == $stop.job and
    $continue.home == $stop.home and
    $continue.ending == $stop.ending and
    $continue.question == $stop.question and
    $stop.gold == ($stop.prefix + [1]) and
    $continue.gold == ($stop.prefix + $stop.home + [1]) and
    $stop.home[0] != 1;
    "reference drift at repeated job period: ($stop.pair)"
  ) |
  {
    pair:$stop.pair, ending:$stop.ending,
    stop:$stop.id, continue:$continue.id,
    shared_prefix_length:($stop.prefix|length),
    period_token:$stop.job[-1], eos_token:$stop.gold[-1],
    home_token:$stop.home[0]
  }
) |
verify((group_by(.ending)|map({ending:.[0].ending,pairs:length})) ==
  [{ending:"now",pairs:64},{ending:"present",pairs:64}];
  "unbalanced terminal word crossing")
