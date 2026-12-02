def rows($file):$file[0]|INDEX(.id);
def n(f):map(select(f))|length;
(rows($native)) as $n|(rows($wrong)) as $x|
map(. as $s|$n[.id] as $b|$x[.id] as $w|$b.baseline.passes[0].assistant_successor as $a|
 ($a.status=="latched") as $reached|
 {target:$reached,reader_same:([$b,$s,$w]|map([.prompt,.home_locator])|unique|length==1),
 prefix_same:([$b,$s,$w]|map(if $reached then .baseline.passes[0].steps[:($a.index+1)] else .baseline.passes[0].steps end)|unique|length==1),
 shared_live:([$b,$s,$w]|map(.baseline.passes[0].assistant_successor)|unique|length==1),
 identical:([$b,$s,$w]|map(.baseline)|unique|length==1),
 control_same:([$b,$w]|map([.baseline.passes[]|del(.assistant_span)])|unique|length==1),
 policy:all([$b,$s,$w][];.baseline.empty_read_retry==.baseline.passes[0].unresolved_missed),
 retry_untouched:(if $s.baseline.empty_read_retry and $b.baseline.empty_read_retry then $s.baseline.passes[1]==$b.baseline.passes[1] else null end),
 control_endpoint:$w.baseline.passes[0].assistant_span.status,accepted:$s.baseline.passes[0].assistant_span.status})|
 {rows:length,targeted:n(.target),untargeted_identical:n((.target|not) and .identical),same_reader_prompt:n(.reader_same),
 same_steps_through_live:n(.prefix_same),same_live_receipt:n(.shared_live),wrong_trace_equal_minus_endpoint_receipt:n(.control_same),
 fixed_retry_predicate:n(.policy),wrong_rejected:n(.control_endpoint=="wrong_address"),correct_accepted:n(.accepted=="latched"),
 both_retried:n(.retry_untouched!=null),both_retried_second_pass_identical:n(.retry_untouched)}
