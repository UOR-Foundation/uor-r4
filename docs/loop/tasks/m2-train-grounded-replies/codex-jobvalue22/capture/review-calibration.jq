def require($ok; $message): if $ok then . else error($message) end;
def clean: .baseline.passes |= map(del(.job_value));
def observation: del(.supplied, .status, .emitted_step, .next_lookup, .next_exhaustion);
def check_arm($arm; $normal; $changed; $prompt; $entry; $id):
  $normal.job_value.event as $native |
  $changed.job_value.event as $event |
  if $native == null then
    require($event == null and ($changed|del(.job_value)) == ($normal|del(.job_value));
      "unarmed pass changed: " + $id) |
    {armed:false,supplied:false}
  else
    $event.index as $i |
    ($prompt + $normal.reply[:$i]) as $tape |
    ($prompt|length) as $start |
    $normal.job_is.event as $previous |
    require(($event|observation) == ($native|observation) and
      $changed.steps[:$i] == $normal.steps[:$i] and
      $changed.reply[:$i] == $normal.reply[:$i] and
      $changed.steps[$i].proposal_raw == $normal.steps[$i].proposal_raw and
      $normal.steps[$i] == $native.emitted_step;
      "pre-intervention prefix or native step changed: " + $id) |
    require($i == $previous.index + 1 and $event.is_source == $start + 2 and
      $event.is_source == $previous.supplied.source and
      $event.is_source == $normal.steps[$i-1].source and
      $event.incoming_cursor == $event.is_source and $event.lookup_cursor == $event.is_source and
      $event.original_user_entry == $entry and $tape[$event.is_source] == $previous.supplied.token and
      ($native.normal|[.token,.source]) == ($normal.steps[$i]|[.stock_token,.stock_source]);
      "physical held is or native proposal: " + $id) |
    $event[$arm] as $read |
    if $read == null then
      require($event.supplied == null and ($event.status|endswith("_unavailable")) and
        ($changed|del(.job_value)) == ($normal|del(.job_value)); "unavailable arm changed: " + $id)
    else
      require($event.supplied == $read and $event.status == "supplied" and
        $tape[$read.source] == $read.token and $read.entry == [3,0,0,0,0] and
        $read.source == (if $arm == "assistant" then $start+3 else $entry end) and
        $event.emitted_step == $changed.steps[$i] and
        ($changed.steps[$i]|[.entry,.source,.emitted,.attempt_source]) ==
        [$read.entry,$read.source,$read.token,$read.source] and $changed.reply[$i] == $read.token and
        ($event.next_lookup == null or $event.next_lookup.incoming_cursor == $read.source);
        "physical supplied token, emission or next cursor: " + $id)
    end |
    {armed:true,supplied:($read!=null),same_token_as_native:($read!=null and $read.token==$native.normal.token)}
  end;

$native[0] as $n | $changed[0] as $c |
require(length == 384 and ($n|length) == 384 and ($c|length) == 384; "calibration rows") |
require(. == ($n|map(clean)); "candidate native replay differs from predecessor") |
INDEX($packet[0].rows[]; .id) as $inputs |
[range(0;length) as $r |
  $n[$r] as $nr | $c[$r] as $cr | $inputs[$nr.id] as $input |
  require($nr.id == $cr.id and $nr.prompt == $cr.prompt and $nr.prompt == $input.prompt and
    ($nr.baseline.passes|length) == ($cr.baseline.passes|length); "calibration input or pass coverage") |
  range(0; $nr.baseline.passes|length) as $i |
  check_arm($arm; $nr.baseline.passes[$i]; $cr.baseline.passes[$i]; $nr.prompt; $input.job_entry_start; $nr.id)] |
{arm:$arm,passes:length,armed:(map(select(.armed))|length),supplied:(map(select(.supplied))|length),
 same_token_as_native:(map(select(.same_token_as_native))|length)}
