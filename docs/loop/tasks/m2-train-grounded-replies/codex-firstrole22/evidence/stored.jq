def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def read: .receipt.lookup.state_lookup;
map(. as $r|.arms.inferred[-1] as $i|.arms.stored[-1] as $s|
 {id,order,mention,wording,matched_passes:((.arms.inferred|length)==(.arms.stored|length)),
  same_tokens:($i.reply==$s.reply and $i.terminal==$s.terminal),same_first_form:($i.form==$s.form and $i.first_opener==$s.first_opener),
  same_sources:([$i.first.actual_read,$i.second.actual_read]==[$s.first.actual_read,$s.second.actual_read]),
  inferred:$s.receipt.inferred,consumed:$s.receipt.consumed,winner:($s|read.winner),
  loaded:[($s|read.rows[])|select(.tier=="own" and .stage=="answer")|[.form,.entries[0].token,.entries[0].right,.entries[0].wrong]],
  exact:$s.exact})|
 {n:length,same_tokens:n(.same_tokens),same_first_form:n(.same_first_form),same_sources:n(.same_sources),
  same_pass_count:n(.matched_passes),exact:n(.exact),native_rows:(map(.loaded|sort)|hist),
  winners:(map([.order,.winner.form,.winner.token])|hist)}
