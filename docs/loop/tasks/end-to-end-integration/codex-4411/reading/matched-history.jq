# Read only paired, physically captured trajectories. Compare the native state before the next election.
def need($ok; $why): if $ok then . else error($why) end;
def digest: type=="string" and test("^[0-9a-f]{64}$");
def pairs($r):
  [range(0;96;4) as $i | $r[$i:$i+4] as $g | $g[0].t.edited_slot as $s |
   need($s==0 or $s==1; "bad edited slot") |
   need(([$g[].t.group_id]|unique|length)==1 and [$g[]|[.t.version,.t.slot]]==[[0,0],[0,1],[1,0],[1,1]]
        and all($g[];.t.edited_slot==$s); "bad group join") |
   {axis:"question",a:$g[0],b:$g[1]}, {axis:"question",a:$g[2],b:$g[3]},
   {axis:"edited_fact",a:$g[$s],b:$g[$s+2]}, {axis:"unaffected_fact",a:$g[1-$s],b:$g[3-$s]}];
def shared($k):
  select((.a.c.emitted|length)>$k and (.b.c.emitted|length)>$k and
         .a.c.emitted[:$k]==.b.c.emitted[:$k]);
def snapshot($k):
  . as $p | .a.c.state_boundaries[$k] as $a | .b.c.state_boundaries[$k] as $b |
  need(([$a,$b]|all(.[];(.carry_i32le_sha256|digest) and (.shift_hist_i32le_sha256|digest))); "missing boundary") |
  {same_prefix_length:($a.tokens_seen==$b.tokens_seen),
   carry_diff:($a.carry_i32le_sha256!=$b.carry_i32le_sha256),
   shift_diff:($a.shift_hist_i32le_sha256!=$b.shift_hist_i32le_sha256),
   next_diff:($p.a.c.emitted[$k]!=$p.b.c.emitted[$k]),
   both_gold_prefix:($p.a.c.emitted[:$k]==$p.a.t.target[:$k] and $p.b.c.emitted[:$k]==$p.b.t.target[:$k]),
   both_gold_next:($p.a.c.emitted[$k]==$p.a.t.target[$k] and $p.b.c.emitted[$k]==$p.b.t.target[$k])};
def n($predicate): map(select(.[$predicate]))|length;
def tally:
  {pairs:length,equal_absolute_position:n("same_prefix_length"),different_carry:n("carry_diff"),different_shift:n("shift_diff"),
   different_next_id:n("next_diff"),different_state_same_next:map(select((.carry_diff or .shift_diff) and (.next_diff|not)))|length,
   different_state_different_next:map(select((.carry_diff or .shift_diff) and .next_diff))|length,
   both_gold_prefix:n("both_gold_prefix"),both_gold_through_next:map(select(.both_gold_prefix and .both_gold_next))|length};
def open_fields:
  . as $p | {query:(.a.x.tail.query!=.b.x.tail.query),read:(.a.x.tail.read!=.b.x.tail.read),
    coarse:(.a.x.tail.h_coarse!=.b.x.tail.h_coarse),fine:(.a.x.tail.h_fine!=.b.x.tail.h_fine),
    id:(.a.x.winner!=.b.x.winner),answer_opener_diff:(.a.t.target[0]!=.b.t.target[0]),
    both_requested:(.a.x.winner==.a.t.target[0] and .b.x.winner==.b.t.target[0]),
    both_rival:(.a.x.winner==.b.t.target[0] and .b.x.winner==.a.t.target[0])};
need($truth[0].cohort=="train" and ($truth[0].rows|length)==96 and ($cap|length)==96 and ($trace|length)==96;"incomplete TRAIN captures") |
[range(96) as $i | $cap[$i] as $c | $trace[$i] as $x | $truth[0].rows[$i] as $t |
 need($c.id==$i and $x.id==$i and $t.id==$i and $t.prefix_u16le_sha256==$c.prefix_u16le_sha256 and
      $t.prefix_u16le_sha256==$x.prefix_u16le_sha256 and $x.winner==$c.emitted[0] and
      $x.carry_i32le_sha256==$c.state_boundaries[0].carry_i32le_sha256 and
      $x.shift_hist_i32le_sha256==$c.state_boundaries[0].shift_hist_i32le_sha256 and
      ([$x.tail.query,$x.tail.read,$x.tail.h_coarse,$x.tail.h_fine]|all(.[];length==1024));"trace/ordinary mismatch") |
 {t:$t,c:$c,x:{winner:$x.winner,tail:{query:$x.tail.query,read:$x.tail.read,h_coarse:$x.tail.h_coarse,h_fine:$x.tail.h_fine}}}] as $r |
pairs($r) as $pairs |
{cohort:"TRAIN",arm:$arm,capture_sha256:$capture_sha,physical_trace_sha256:$trace_sha,
 axes:[$pairs|group_by(.axis)[]|. as $p|[.[]|open_fields] as $fields|
 {axis:$p[0].axis,opening:{pairs:length,different_query:($fields|n("query")),different_read:($fields|n("read")),
   different_coarse_features:($fields|n("coarse")),different_fine_features:($fields|n("fine")),different_id:($fields|n("id")),
   different_requested_openers:([$fields[]|select(.answer_opener_diff)]|{pairs:length,both_requested:n("both_requested"),both_rival:n("both_rival"),different_id:n("id")})},
  self_fed:[range(5) as $k | [$p[]|shared($k)|snapshot($k)] | tally + {next_offset:$k}]}]}
