# Inputs are the verified released TRAIN packet only. No text enters the output.
def need($ok; $label): if $ok then . else error($label) end;
def n($rows; pred): [$rows[]|select(pred)]|length;
def tally($rows; f): [$rows[]|f]|group_by(.)|map({value:.[0],count:length});
def total($rows; f): [$rows[]|f]|add;
def exposure($rows; $rival; $form):
  [$rows[]|. as $r|($r.slot + $rival)%2 as $s|$r.sites[$s][] as $i|
    if $form=="position" then [$r.version,$i]
    elif $form=="opening_lag" then [$r.version,$r.prefix-1-$i]
    elif $form=="site_by_answer_offset" then range(0;$r.targets)|[$r.version,$i,.]
    elif $form=="site_by_absolute_loss" then range(0;$r.targets)|[$r.version,$i,$r.prefix-1+.]
    elif $form=="site_by_eos" then [$r.version,$i,$r.prefix+$r.targets-2]
    elif $form=="site_by_eos_offset" then [$r.version,$i,$r.targets-1]
    elif $form=="lexical" then range(0;$r.targets-1)|0
    elif $form=="target" then range(0;$r.targets)|0
    else error("invalid exposure form") end
   ]|sort;
def both($rows; $form): exposure($rows;0;$form)==exposure($rows;1;$form);
def row($i; $j; $audit):
  ($truth[0].rows[$i*4+$j]) as $t | ($proj[0].rows[$t.id]) as $p |
  ($aligned[$i].lanes[$j]) as $a | ($exchanged[$i].lanes[$j]) as $x |
  ($truth[0].rows[$i*4+($j+1-2*($j%2))].target) as $partner |
  ($p.prefix|length) as $prefix | ($t.target|length) as $targets |
  ($audit.original_token_distances_to_prediction_for_both_facts[$j]) as $d |
  null | need(
    $t.id==$i*4+$j and $t.version==($j/2|floor) and $t.slot==$j%2 and
    $p.id==$t.id and $a.id==$t.id and $x.id==$t.id and $t.group_id==$audit.group_id and
    $t.edited_slot==$audit.edited_slot and $audit.prefix_lengths[$j]==$prefix and
    $audit.target_lengths[$j]==$targets and $p.prefix[0]==0 and $t.target[-1]==1 and
    ($t.target[:-1]|all(.[]; .>=2 and .<4096)) and
    $a.input_ids==($p.prefix+$t.target) and $x.input_ids==($p.prefix+$partner) and
    $a.response_mask==[(range(0;$prefix)|0),(range(0;$targets)|1)] and
    $x.response_mask==[(range(0;$prefix)|0),(range(0;($partner|length))|1)] and
    ($d|length)==2 and all($d[]; length>0 and all(.[]; .>0 and .<$prefix-1));
    "native row, exchange, masks or source census disagree")
  | ($d|map(map($prefix-1-.))) as $sites
  | need(($sites[0][-1]<$sites[1][0]) and
     all($sites[]; . as $s | $s == [range($s[0];$s[-1]+1)]); "invalid original source interval")
  | {id:$t.id,version:$t.version,slot:$t.slot,prefix:$prefix,targets:$targets,sites:$sites,
     source_ids:[$sites[]|map($p.prefix[.])],
     widths:($sites|map(length)),signed_displacement:($sites[$t.slot][0]-$sites[1-$t.slot][0]),
     exchanged_targets:([$x.response_mask[]|select(.==1)]|length)};
def group($i):
  $census[0].groups_audit[$i] as $a |
  null | need($aligned[$i].group_id==$a.group_id and $exchanged[$i].group_id==$a.group_id
      and ($aligned[$i].lanes|length)==4 and ($exchanged[$i].lanes|length)==4
      and ($a.prefix_lengths|length)==4 and ($a.target_lengths|length)==4
      and ($a.original_token_distances_to_prediction_for_both_facts|length)==4 and
      ($a.edited_slot==0 or $a.edited_slot==1); "wrong TRAIN article joins")
  | [range(0;4)|row($i;.;$a)] as $r
  | need($r[0].sites==$r[1].sites and $r[2].sites==$r[3].sites and
    $r[0].source_ids==$r[1].source_ids and $r[2].source_ids==$r[3].source_ids and
    $r[0].source_ids[1-$a.edited_slot]==$r[2].source_ids[1-$a.edited_slot] and
    $r[0].source_ids[$a.edited_slot]!=$r[2].source_ids[$a.edited_slot];
    "question changed source addresses/IDs or edit did not isolate a source")
  | ($r[0].sites[1][0]-$r[0].sites[0][0]) as $gap
  | {article:$i+1,edited_slot:$a.edited_slot,lanes:($r|map(del(.source_ids))),
      equal_source_width:all($r[];.widths[0]==.widths[1]),
      source_positions_unchanged_on_edit:($r[0].sites==$r[2].sites),
      question_reverses_signed_source_displacement:($r|map(.signed_displacement)==[-$gap,$gap,-$gap,$gap]),
      source_gap:$gap,
      source_starts_by_version:[($r[0].sites|map(.[0])),($r[2].sites|map(.[0]))],
      widths_by_version:[$r[0].widths,$r[2].widths],
      question_prefix_length_delta_q1_minus_q0:[$r[1].prefix-$r[0].prefix,$r[3].prefix-$r[2].prefix],
      target_lengths:($r|map(.targets)),
      same_question_lengths:($r[0].prefix==$r[1].prefix and $r[2].prefix==$r[3].prefix),
      same_cross_question_target_lengths:($r[0].targets==$r[1].targets and $r[2].targets==$r[3].targets),
      target_lengths_unchanged_on_edit:($r[0].targets==$r[2].targets and $r[1].targets==$r[3].targets),
      prompt_lengths_unchanged_on_edit:($r[0].prefix==$r[2].prefix and $r[1].prefix==$r[3].prefix),
      same_omitted_source_positions:both($r;"position"),
      same_omitted_opening_lags:both($r;"opening_lag"),
      same_omitted_site_by_answer_offset:both($r;"site_by_answer_offset"),
      same_omitted_site_by_absolute_loss:both($r;"site_by_absolute_loss"),
      same_omitted_site_by_eos_offset:both($r;"site_by_eos_offset"),
      same_omitted_site_by_absolute_eos:both($r;"site_by_eos"),
      opportunities:{asked:(exposure($r;0;"target")|length),rival:(exposure($r;1;"target")|length),
          asked_lexical:(exposure($r;0;"lexical")|length),rival_lexical:(exposure($r;1;"lexical")|length),
          asked_eos:(exposure($r;0;"site_by_eos")|length),rival_eos:(exposure($r;1;"site_by_eos")|length)}};
def summary($g):
  [$g[].lanes[]] as $r |
  {articles:($g|length),histories:($r|length),
   equal_width_articles:n($g;.equal_source_width),
   equal_width_and_edited_earlier:n($g;.equal_source_width and .edited_slot==0),
   equal_width_and_edited_later:n($g;.equal_source_width and .edited_slot==1),
   relative_site_is_earlier:n($r;.signed_displacement<0),
   relative_site_is_later:n($r;.signed_displacement>0),
   source_addresses_preserved_on_edit:n($g;.source_positions_unchanged_on_edit),
   question_reverses_signed_site_displacement:n($g;.question_reverses_signed_source_displacement),
   same_question_lengths:n($g;.same_question_lengths),
   same_cross_question_target_lengths:n($g;.same_cross_question_target_lengths),
   target_lengths_unchanged_on_edit:n($g;.target_lengths_unchanged_on_edit),
   prompt_lengths_unchanged_on_edit:n($g;.prompt_lengths_unchanged_on_edit),
   matches:{version_absolute_omitted_positions:n($g;.same_omitted_source_positions),
      version_omitted_opening_lags:n($g;.same_omitted_opening_lags),
      version_site_by_answer_offset:n($g;.same_omitted_site_by_answer_offset),
      version_site_by_absolute_loss:n($g;.same_omitted_site_by_absolute_loss),
      version_site_by_eos_offset:n($g;.same_omitted_site_by_eos_offset),
      version_site_by_absolute_eos:n($g;.same_omitted_site_by_absolute_eos)},
   target_events:total($r;.targets),eos_events:($r|length),
   opportunities:{asked:total($g;.opportunities.asked),rival:total($g;.opportunities.rival),
      asked_lexical:total($g;.opportunities.asked_lexical),rival_lexical:total($g;.opportunities.rival_lexical),
      asked_eos:total($g;.opportunities.asked_eos),rival_eos:total($g;.opportunities.rival_eos)},
   omitted_target_total_equal:n($g;.opportunities.asked==.opportunities.rival),
   omitted_target_total_asked_higher:n($g;.opportunities.asked>.opportunities.rival),
   omitted_target_total_rival_higher:n($g;.opportunities.rival>.opportunities.asked),
   question_prefix_length_delta_range:([$g[].question_prefix_length_delta_q1_minus_q0[]]|[min,max]),
   exchanged_target_length_diff_lanes:n($r;.targets!=.exchanged_targets),
   source_gap_range:([$g[].source_gap]|[min,max]),
   signed_position_delta_histogram:tally($r;.signed_displacement)};
null
| need(($census|length)==1 and $census[0].schema=="uor-r4.4411-recurrent-transfer-census/1" and
    $census[0].cohort=="train" and $census[0].groups==24 and $census[0].reply_examples==96 and
    $census[0].supervised_tokens_per_pass==654 and $census[0].eos_per_pass==96 and
    ($census[0].groups_audit|length)==24 and ($truth|length)==1 and ($proj|length)==1 and
    $truth[0].schema=="uor-r4.4411-recurrent-transfer-truth/1" and $truth[0].cohort=="train" and
    $proj[0].schema=="uor-r4.4402-natural-prefixes/1" and
    $proj[0].tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
    ($truth[0].rows|length)==96 and ($proj[0].rows|length)==96 and
    ($aligned|length)==24 and ($exchanged|length)==24; "wrong released TRAIN schema or census")
| [range(0;24)|group(.)] as $g
| {schema:"uor-r4.4411-train-source-credit-feasibility/1",cohort:"train",packet_members_sha256:$packet,
    all:summary($g),equal_width:summary([$g[]|select(.equal_source_width)]),
    unequal_width:summary([$g[]|select(.equal_source_width|not)]),
    equal_width_article_ordinals:[$g[]|select(.equal_source_width)|.article],
    equal_target_length_article_ordinals:[$g[]|select(.same_cross_question_target_lengths)|.article],
    articles:[$g[]|del(.lanes)]}
