def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
[.[]|.baseline as $b|$b.passes[0] as $p|
 {retry:$b.empty_read_retry,first_steps:($p.steps|length),extra_steps:([$b.passes[1:][]|.steps|length]|add//0),
  missed:[$p.miss_events[]|select(.resolution=="unresolved")|[.index,.form,.dependency.failure]],
  entry:($p.home_entry|if . then [.action,.incoming_cursor,.inherited_source,.inherited_token,.actual_source,.actual_token] else null end)}]|
 {rows:length,first_steps:(map(.first_steps)|add),extra_steps:(map(.extra_steps)|add),retry:([.[]|select(.retry)]|
 {rows:length,miss_patterns:hist(.missed),entry_patterns:hist(.entry)})}
