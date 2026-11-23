def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def obs($p;$home):
  ($p.cursor_trace // []) as $trace | $trace[0:-1] as $body | $trace[-1] as $after |
  {literal:$p.wrong,physical:$p.physical_wrong,closed:$p.physical,entered:$p.entered,copied:$p.copied,
   gate:$p.gate,terminal:$p.terminal,entry:$body[0],
   sources:[$body[].source],incoming:[$body[].incoming_cursor],lookup:[$body[].lookup_cursor],actions:[$body[].action],
   next:$after,period:$body[-1],source_ok:($p.entered and ($body|length)>0 and
    [$body[].source]==[range($home;$home+($body|length))] and $body[-1].emitted==16),
   advances_ok:($p.entered and ($body|length)>1 and
    [$body[1:][]|.incoming_cursor]==[range($home;$home+($body|length)-1)] and
    [$body[1:][]|.lookup_cursor]==[range($home;$home+($body|length)-1)]),
   span_period:$p.span.period_source,span_output_period:$p.span.period_index,span_released:$p.span.release_index,
   span_stop:$p.span.stop,eos_release:$p.eos_release,value_read:$p.value_read,gate_status:$p.prior_gate.status};
map(INDEX(.id)) as [$bs,$as,$ws]|
[$bs[] as $r | $r.passes[-1] as $b | $as[$r.id].passes[-1] as $a | $ws[$r.id].passes[-1] as $w |
 {id:$r.id,order:$r.order,stop:$r.stop,home:$r.home,job:$r.job,owed:$r.owed,
  b:obs($b;$r.home),a:obs($a;$r.home),w:obs($w;$r.home)}] as $rows |
($rows|map(select(.stop=="home"))) as $homes |
{total:($rows|length),home:($homes|length),gains:($homes|n(.a.closed and (.b.closed|not))),losses:($homes|n(.b.closed and (.a.closed|not))),
 both_orders:($homes|hist([.order,.b.entered,.a.entered,.a.closed])),
 cursor_paths:([$homes[]|. as $row|["b","a","w"][] as $arm |$row[$arm]|{arm:$arm,entry:.entered,contiguous:.source_ok,
   advances_ok,period:.period.emitted,release:(.span_released!=null),after:.next.emitted,terminal}]|hist([.arm,.entry,.contiguous,.advances_ok,.period,.release,.after,.terminal])),
 entry_decisions:($homes|hist([.b.gate_status,.a.value_read.status,.w.value_read.status])),
 base_visible_errors:($homes|map(select(.b.literal!=null))|hist(.b.literal[0:3])),
 auth_visible_errors:($homes|map(select(.a.literal!=null))|hist(.a.literal[0:3])),
 examples:([first($homes[]|select((.b.entered|not) and .a.entered)),first($homes[]|select(.b.entered and .a.entered)),
   first($homes[]|select((.a.closed|not) and .b.literal!=null)),first($homes[]|select(.b.closed and (.a.closed|not)))]|map(select(.!=null))|unique_by(.id))}
