def anyword: any(.[];.>0);
def positive($s): map(select(.[$s]))|length;
def totals:
  {rows:length,requested_gradient:positive("own_grad"),rival_gradient:positive("other_grad"),
   requested_isolated:positive("own_isolated"),rival_isolated:positive("other_isolated"),
   requested_omission:positive("own_omit"),rival_omission:positive("other_omit"),
   requested_key_omission:positive("own_k"),requested_value_omission:positive("own_v"),
   requested_both_kv_omission:positive("own_both"), rival_both_kv_omission:positive("other_both"),
   requested_key_changed_words_range:(map(.own_key_words)|[min,max]),
   requested_value_changed_words_range:(map(.own_value_words)|[min,max]),
   rival_key_changed_words_range:(map(.other_key_words)|[min,max]),
   rival_value_changed_words_range:(map(.other_value_words)|[min,max])};
def stats:
    [.rows[] | . as $r | .outcome[$r.requested] as $x |
    .outcome[(if $r.requested=="a" then "b" else "a" end)] as $y |
    $x.omission_changes_full_update as $o | $y.omission_changes_full_update as $rival |
    {family:(.pair|split("/")[0]),requested,condition,
    own_grad:($x.gradient_nonzero[:2]|anyword),other_grad:($y.gradient_nonzero[:2]|anyword),
    own_isolated:($x.isolated_update[:4]|anyword),other_isolated:($y.isolated_update[:4]|anyword),
    own_omit:($o[:4]|anyword),other_omit:($rival[:4]|anyword),own_k:($o[:2]|anyword),own_v:($o[2:4]|anyword),
    own_key_words:($o[:2]|add),own_value_words:($o[2:4]|add),other_key_words:($rival[:2]|add),other_value_words:($rival[2:4]|add),
    own_both:(($o[:2]|anyword) and ($o[2:4]|anyword)),other_both:(($rival[:2]|anyword) and ($rival[2:4]|anyword)),
    reach:(($x.gradient_nonzero[:2]|anyword) and ($o[:4]|anyword))}] |
    {overall:totals, strata:(group_by(.family,.requested)|map({family:.[0].family,requested:.[0].requested,
       reach:(map(select(.reach))|length),stats:totals})),
     rows_with_both_omissions:map(select(.own_omit and .other_omit))|length};
($train[0]|stats) as $t | ($fixed[0]|stats) as $f |
if $t.overall.rows!=36 or $f.overall.rows!=12 or ($t.strata|length)!=4 or ($t.strata|any(.[];.stats.rows!=9)) then error("wrong roster")
else {schema:"4410-source-omission-summary/1",train:$t,fixed_target:$f,
   source_gate:($t.strata|all(.[];.reach>0)),train_batch_requested:$train[0].batch_a_requested_b_rival.a,
   train_batch_rival:$train[0].batch_a_requested_b_rival.b}
end
