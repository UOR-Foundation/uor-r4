def ensure($ok; $reason): if $ok then . else error($reason) end;
def clean:
  .baseline.passes |= map(del(.job_is, .form_order.job_is) |
    if .form_order then .form_order.mode = "assistant" else . end);
def entry($read):
  [$read.entry,$read.token,$read.source];
def select_arm($mode; $pass; $normal; $prompt; $id):
  $pass.job_is.event as $event |
  $normal.job_is.event as $native |
  $event.index as $i |
  ensure($event == null and $native == null or
    ($event | del(.supplied,.status)) == ($native | del(.supplied,.status));
    "pre-read observation differs: "+$id) |
  if $event == null then
    ensure($pass.steps == $normal.steps and $pass.reply == $normal.reply;
      "unarmed raw replay differs: "+$id) |
    {mode:$mode,armed:false}
  else
    ensure($normal.steps[:$i] == $pass.steps[:$i] and
      $normal.reply[:$i] == $pass.reply[:$i]; "raw prefix differs: "+$id) |
    $pass.form_order.event as $job |
    ensure($i == $job.decision.index + 1 and
      $pass.steps[$i-1].source == $event.job_source and
      ($event.job_token == null or $pass.reply[$i-1] == $event.job_token); "job source decision differs: "+$id) |
    ($prompt + $pass.reply[:$i]) as $tape |
    ($prompt | length) as $start |
    if $event.successor_source != null then
      ensure($event.job_source == $start+1 and
        $event.incoming_cursor == $event.job_source and $event.lookup_cursor == $event.job_source and
        $tape[$event.job_source] == $event.job_token and
        $event.successor_source == $event.job_source + 1 and
        $tape[$event.successor_source] == $event.successor_token;
        "successor physical readback differs: "+$id)
    else . end |
    $event.supplied as $read |
    ensure(($normal.steps[$i] | [.stock_token,.stock_source]) == [$native.normal.token,$native.normal.source];
      "native recorded proposal differs: "+$id) |
    ensure($normal.steps[$i].proposal_raw == $pass.steps[$i].proposal_raw;
      "held proposal words differ: "+$id) |
    if $read == null then
      ensure(($event.status | endswith("unavailable")) or $event.status == "job_source_unverified";
        "missing supply has unexpected status: "+$id) |
      ensure($normal.steps[$i:] == $pass.steps[$i:];
        "miss changed emission: "+$id)
    else
      ensure($event.status == "supplied"; "supplied status: "+$id) |
      if $mode == "successor" then
        ensure($read.source == $event.successor_source and
          $read.token == $event.successor_token and $read.source != null;
          "supplied successor differs: "+$id)
      else
        ensure($read == $event.literal and $read.entry == [1,0,0,0,$read.token] and
          $read.source == null and $read.slot != null and $read.rank != null;
          "supplied held literal differs: "+$id)
      end |
      ensure([$read.token,$read.source] == [$pass.steps[$i].emitted,$pass.steps[$i].source] and
        $pass.reply[$i] == $read.token; "emission differs from supplied proposal: "+$id) |
      ensure(($pass.steps[$i+1] == null or $pass.steps[$i+1].incoming_cursor == $read.source) and
        $pass.steps[$i].entry == $read.entry and $pass.steps[$i].attempt_source == $read.source;
        "selected cursor or entry differs: "+$id) |
      if $mode == "literal" then
        ensure($pass.steps[$i].raw[21] == 4294967295;
          "literal retained a source: "+$id)
      else . end
    end |
    {mode:$mode,armed:true,status:$event.status,
     supplied:($read != null),same_token_as_native:($read != null and $read.token == $native.normal.token),
     native_source:$native.normal.source}
  end;

$native[0] as $n |
$successor[0] as $s |
$literal[0] as $l |
ensure(length==384 and ($n|length)==384 and ($s|length)==384 and ($l|length)==384;
  "historical row census") |
ensure(. == ($n | map(clean)); "candidate native changed predecessor replay") |
[range(0;length) as $r |
  $n[$r] as $row |
  $s[$r] as $sr |
  $l[$r] as $lr |
  ensure([$row.id,$row.prompt] == [$sr.id,$sr.prompt] and
    [$row.id,$row.prompt] == [$lr.id,$lr.prompt]; "historical inputs differ") |
  range(0; $row.baseline.passes|length) as $p |
  $row.baseline.passes[$p] as $np |
  ensure($sr.baseline.passes[$p]!=null and $lr.baseline.passes[$p]!=null; "missing matched pass") |
  (select_arm("successor"; $sr.baseline.passes[$p]; $np; $row.prompt; $row.id),
   select_arm("literal"; $lr.baseline.passes[$p]; $np; $row.prompt; $row.id))
] |
group_by(.mode) |
map({mode:.[0].mode,passes:length,
  armed:(map(select(.armed))|length),
  supplied:(map(select(.supplied))|length),
  same_token_as_native:(map(select(.same_token_as_native))|length),
  native_sourced_same_token:(map(select(.same_token_as_native and .native_source!=null))|length),
  statuses:(group_by(.status)|map({status:.[0].status,count:length}))})
