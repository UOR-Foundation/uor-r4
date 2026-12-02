def require($test;$reason):if $test then . else error($reason) end;
def view:{exact,terminal,error,is_source,value,release,copy_steps,is_outcome};
def counts($a;$tag):[.arms[$a].passes[0].accounted[]|select(.resolution==$tag)]|length;
def base: .arms.baseline;
map(. as $r|["entry","advance","both","wrong","stale"] as $arms|
 require(all($arms[]; . as $a|$r|.arms[$a].passes[0]|view==($r|base.passes[0]|view));"first attempt, source, or period changed")|
 require(all($arms[]; . as $a|$r|.arms[$a].retry==(.arms[$a].passes[0].unresolved>0));"incorrect selected retry")|
 require(all($arms[]; . as $a|$r|(.arms[$a].retry|not) or
   (.arms[$a].passes[-1]|view)==($r|base.passes[-1]|view));"retry output changed")|
 (counts("both";"entry_alternative")) as $e|
 (counts("both";"advance_alternative")) as $a|
 require(counts("entry";"entry_alternative")==$e and counts("stale";"entry_alternative")==$e and
   counts("advance";"entry_alternative")==0 and counts("wrong";"entry_alternative")==0 and
   counts("advance";"advance_alternative")==$a and counts("wrong";"advance_alternative")==$a and
   counts("entry";"advance_alternative")==0 and counts("stale";"advance_alternative")==0;"control isolation")|
 require((base.passes[0].unresolved-$e-$a)==.arms.both.passes[0].unresolved and
   (base.passes[0].unresolved-$e)==.arms.entry.passes[0].unresolved and
   (base.passes[0].unresolved-$a)==.arms.advance.passes[0].unresolved;"unattributed obligation change")|
 {id,pair,intent,ending,entry:$e,advances:$a,first_wrong:.arms.both.passes[0].error,baseline_wrong:base.passes[-1].error,
  combined_wrong:.arms.both.passes[-1].error,baseline_retry:base.retry,both_retry:.arms.both.retry,
  entry_control:.arms.wrong.passes[0].copy_evidence.entry,advance_control:.arms.stale.passes[0].copy_evidence.advance,
  period:.arms.both.passes[0].release,is_source:.arms.both.passes[0].is_source})|
{rows:length,groups:(group_by(.ending)|map({ending:.[0].ending,rows:length,accepted_entries:(map(.entry)|add),
  certified_advances:(map(.advances)|add),suppressed:(map(select(.baseline_retry and (.both_retry|not)))|length),
  wrong_sources:([.[].entry_control|select(.presented_source!=null)|. as $e|
     {same_token:($e.token==$e.presented_token),distinct_address:($e.source!=$e.presented_source),outcome}]|
     group_by(.)|map(.[0]+{n:length})),
  stale_cursors:([.[].advance_control[]?|select(.presented_cursor!=null)|. as $e|
     {cursor_difference:($e.incoming_cursor-$e.presented_cursor),outcome}]|group_by(.)|map(.[0]+{n:length}))})),
 witnesses:(sort_by(.pair,.intent)|group_by([.ending,.intent,(.first_wrong==null),(.combined_wrong==null)])|map(first))}
