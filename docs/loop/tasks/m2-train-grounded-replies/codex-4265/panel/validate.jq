def require($ok; $why): if $ok then . else error($why) end;
def count($rows; $expected; $cohort):
  require(($rows|length)==$expected and ($rows|map(.id)|unique|length)==$expected;
    "wrong size or duplicate IDs in " + $cohort);
def balanced_action:
  group_by(.pair) | all(.[];
    length==2 and (sort_by(.horizon) as [$stop,$long] |
      $stop.completion=="stop" and $stop.horizon==3 and $long.horizon==4 and
      $stop.prefix==$long.prefix and $stop.instruction!=$long.instruction and
      $stop.units==$long.units[:3] and
      $stop.expected[:-1]==$long.expected[:$long.decision_offset]));
def balanced_role:
  group_by(.role_pair) | all(.[];
    length==2 and (sort_by(.requested_order) as [$left,$right] |
      $left.requested_order=="home-job" and $right.requested_order=="job-home" and
      $left.order==$right.order and $left.fact==$right.fact and $left.horizon==$right.horizon and
      $left.instruction==$right.instruction and $left.directions!=$right.directions and
      $left.units[0].source_start==$right.units[1].source_start and
      $left.units[1].source_start==$right.units[0].source_start));
def balanced_declarations:
  group_by([.fact,.wording,.horizon,.requested_order]) | all(.[];
    length==2 and (sort_by(.order) as [$job_first,$home_first] |
      $job_first.order==0 and $home_first.order==1 and
      $job_first.expected==$home_first.expected and $job_first.turns[1]!=$home_first.turns[1] and
      ([$job_first.units[:2][]|select(.role=="job").source_start][0] <
       [$job_first.units[:2][]|select(.role=="home").source_start][0]) and
      ([$home_first.units[:2][]|select(.role=="job").source_start][0] >
       [$home_first.units[:2][]|select(.role=="home").source_start][0])));
def valid_row:
  . as $row | .second_suffix as $suffix | .units as $units |
  ($row.turns|length)==2 and
  $row.first_prompt[0]==0 and $suffix[:4]==[201,55,2728,28] and $suffix[-6:]==[201,35,560,652,714,28] and
  $row.expected==([$units[]|.opener[],.body[]]+[1]) and ($row.expected|length)<=48 and
  ($row.expected[:-1]|index(1))==null and
  $row.alternate_offset==$units[2].output_start and
  $row.decision_offset==(if $row.horizon==3 then ($row.expected|length)-1 else $units[3].output_start end) and
  ($units|length)==$row.horizon and
  ([$units[].role]==(if $row.requested_order=="job-home" then ["job","home","job","home"][:$row.horizon]
    else ["home","job","home","job"][:$row.horizon] end)) and
  all($units[]; . as $unit |
    .source_start>=4 and .source_period<($suffix|length)-6 and .body[-1]==16 and
    $suffix[.source_start:.source_period+1]==.body and
    .rival_offset!=.source_start and .rival_offset>=4 and .rival_offset<($suffix|length)-6 and
    $suffix[.rival_offset]==.body[0] and $suffix[.rival_offset+1]!=.body[1] and
    $row.expected[.output_start:.output_start+((.opener+.body)|length)]==(.opener+.body));

$train[0] as $t | $held[0] as $h | $role[0] as $r |
count($t;256;"train") | count($h;256;"held") | count($r;128;"role-order") |
count($regress[0];16;"regress") | count($stops[0];16;"stops") | count($prior[0];128;"prior") |
require(([$t[],$h[],$r[],$regress[0][],$stops[0][],$prior[0][]]|map(.id)|unique|length)==800;
  "an input appears in more than one cohort") |
require(([$t[],$h[],$r[]]|map(.turns[1])|unique|length)==640; "a second turn repeats across new cohorts") |
require(([$t[],$h[],$r[]]|map(.units[0].body[0])|unique|length)==32;
  "shared fact heads repeat across supposedly disjoint pairs") |
require(all($t[],$h[],$r[]; valid_row); "target, source, rival, or prompt framing failed") |
require(all($t,$h,$r; balanced_action and balanced_declarations); "paired action or declaration reversal failed") |
require(all($t,$r; balanced_role); "paired requested role order failed") |
require(all($h[]; .requested_order=="job-home"); "primary held cohort must test third job") |
{train:($t|length),train_role_pairs:($t|[.[].role_pair]|unique|length),
 held:($h|length),held_action_pairs:($h|[.[].pair]|unique|length),
 role_order:($r|length),held_role_pairs:($r|[.[].role_pair]|unique|length),
 regress:($regress[0]|length),stops:($stops[0]|length),prior:($prior[0]|length),
 disjoint_value_heads:32,
 caps:([$t[],$h[],$r[]]|group_by(.cohort)|map({cohort:.[0].cohort,
   max_expected:(map(.expected|length)|max),max_suffix:(map(.second_suffix|length)|max)}))}
