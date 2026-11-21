def require($ok; $message): if $ok then . else error($message) end;
def only_document($name; $input):
  if ($input|length) == 1 then $input[0] else error("expected one \($name) document") end;
def is_u32: type == "number" and . == floor and . >= 0 and . < 4294967296;
def word_option: if . == 4294967295 then null else . end;
def valid_source($context; $source):
  $source == null or (($source|is_u32) and $source < ($context|length));
def first_difference($actual; $gold):
  [range(0; [($actual|length), ($gold|length)]|max) |
    select($actual[.] != $gold[.])][0] // null;
def sequence_at($tokens; $offset; $sequence):
  $offset >= 0 and $tokens[$offset:($offset+($sequence|length))] == $sequence;
def marker_at($tokens; $offset; $marker):
  any(range(0; $marker|length); sequence_at($tokens; $offset - .; $marker));
def protocol_boundary($tokens; $offset):
  any(0,1,201; . == $tokens[$offset])
  or marker_at($tokens; $offset; [55,2728,28])
  or marker_at($tokens; $offset; [35,560,652,714,28]);
def valid_gold($tokens):
  ($tokens|type) == "array" and all($tokens[]; is_u32)
  and $tokens[-1] == 1 and all($tokens[:-1][]; . != 1);
def projected($arm): {reply:$arm.reply, raw:[$arm.steps[].raw], empty_read_retry:$arm.empty_read_retry};
def expected_terminal($reply):
  if $reply[-1] == 1 then "eos" elif ($reply|length) == 48 then "cap" else "exhausted" end;
def validate_steps($prompt; $pass; $name):
  require(($pass.reply|type) == "array" and ($pass.steps|type) == "array"
          and ($pass.reply|length) <= 48 and ($pass.steps|length) == ($pass.reply|length)
          and all($pass.reply[:-1][]; . != 1); "invalid reply \($name)") |
  reduce range(0; $pass.steps|length) as $i (.;
    $pass.steps[$i] as $s | ($prompt + $pass.reply[:$i]) as $context |
    $s.raw as $raw | ($i == 0 or $pass.steps[$i-1].source == $s.cursor) as $carries |
    ($s.cursor == null or $s.cursor + 1 >= ($prompt|length)) as $no_ahead |
    (if $no_ahead then null else $prompt[$s.cursor+1] end) as $ahead |
    require(($raw|length) == 23 and all($raw[]; is_u32)
            and $s.index == $i and $s.kind == $raw[0] and $s.form_index == ($raw[1]|word_option)
            and $s.form == ($raw[2]|word_option)
            and $s.empty_pass == $raw[3] and $s.empty_row == $raw[4] and $s.entry == $raw[16:21]
            and $s.cursor == ($raw[14]|word_option) and ($raw[15]|word_option) == $ahead
            and $s.source == ($raw[21]|word_option) and $s.emitted == $raw[22]
            and $s.emitted == $pass.reply[$i]
            and valid_source($context; $s.source)
            and ($s.source == null or $context[$s.source] == $s.emitted)
            and (if $i == 0 then $s.cursor == null else $carries end);
            "invalid native transition \($name)/\($i)"));
def score($arm; $gold):
  first_difference($arm.reply; $gold) as $first |
  {first:$first, exact:($first == null), terminal:expected_terminal($arm.reply),
   actual:(if $first==null then null else $arm.reply[$first] end),
   expected:(if $first==null then null else $gold[$first] end),
   source:(if $first==null then null else $arm.steps[$first].source end)};
def step_source($step):
  if $step == null then null else
    {i:$step.index,cursor:$step.cursor,source:$step.source,token:$step.emitted,
     cause:$step.entry[0],raw_kind:$step.kind}
  end;
