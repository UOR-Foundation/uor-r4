def check($ok; $why): if $ok then . else error($why) end;
def hist: map(tostring)|sort|group_by(.)|map({key:.[0],value:length})|from_entries;
def indexed($r):
    $r.first_wrong as $events |
    check(($events|length)==12-$r.strict_exact_through_eos and
          ($events|map(.row)|unique|length)==($events|length) and
          all($events[]; .row>=0 and .row<12 and .row==(.row|floor) and
              .offset>=0 and .offset<32 and .offset==(.offset|floor) and
              (.expected_original_id!=.emitted_original_id)); "grade does not have one valid first mismatch per inexact row") |
    reduce $events[] as $e ({}; .[$e.row|tostring]=$e);
def cmp_at($s;$o):
    if $s==null and $o==null then "both_exact"
    elif $s!=null and $o==null then "repaired_to_exact"
    elif $s==null and $o!=null then "regressed_from_exact"
    elif $o.offset>$s.offset then "later_first_wrong"
    elif $o.offset<$s.offset then "earlier_first_wrong"
    elif $o.expected_original_id!=$s.expected_original_id then error("same row/offset changed reference")
    elif $o.emitted_original_id!=$s.emitted_original_id then "same_offset_different_id"
    else "same_offset_same_id" end;
def count_true: map(select(.==true))|length;
def arm($base):
   .arm as $name | .result as $r | indexed($r) as $e |
   [range(0;12)|tostring|cmp_at($base[.];$e[.])]|hist as $move |
   check(($move|[.[]]|add)==12; "paired movement did not cover 12 rows") |
   check(($r.terminal.eos+$r.terminal.cap+$r.terminal.invalid_bos)==12
         and ($r.by_article|length)==2 and [$r.by_article[].article_ordinal]==[0,1];
         "terminal or article roster differs") |
   [$r.by_article[] | .article_ordinal as $g |
    .edit_directions[] | .edited_source_slot as $s |
    (. + {affected_original_exact:($e[($g*6+$s)|tostring]==null),
          affected_edited_exact:($e[($g*6+2*($s+1)+$s)|tostring]==null)})] as $dirs |
   check(($dirs|length)==4 and [$dirs[].edited_source_slot]==[0,1,0,1];
         "expected four directional edit opportunities") |
   {arm:$name,exact:$r.strict_exact_through_eos,articles_6_of_6:([$r.by_article[].all_six_exact]|count_true),
    terminal:$r.terminal,reference_roles_exact:$r.exact_by_reference_role,
    affected_original_exact:([$dirs[].affected_original_exact]|count_true),
    affected_edited_exact:([$dirs[].affected_edited_exact]|count_true),
    affected_exact_edit_flip:([$dirs[].exact_edit_flip]|count_true),
    affected_raw_edit_changed:([$dirs[].raw_edit_changed]|count_true),
    affected_repeated_prior_reference:([$dirs[].repeated_prior_reference]|count_true),
    unaffected_raw_invariance:([$dirs[].raw_unaffected_invariance]|count_true),
    unaffected_exact_invariance:([$dirs[].exact_unaffected_invariance]|count_true),
    first_wrong_0based_offset:([$r.first_wrong[].offset]|hist),
    first_wrong_expected_original_id:([$r.first_wrong[].expected_original_id]|hist),
    first_wrong_emitted_original_id:([$r.first_wrong[].emitted_original_id]|hist),
    movement_vs_stock:$move};
check(.schema=="uor-r4.73-single-source-linear-ordinary-grade/1" and .cohort=="train" and
    .total_grade_observations==60 and .histories_per_arm==12 and .stock_null_exact and .cap==32 and
    .held_opened==false and [.arms[].arm]==["frozen","stock-unmasked","zero-redirection","omit-asked","omit-rival"];
    "not the one sealed diagnostic grade") |
(indexed(.arms[1].result)) as $stock |
check((indexed(.arms[2].result))==$stock and .arms[1].capture_sha256==.arms[2].capture_sha256;
    "stock and zero failed sealed first-error/capture comparison") |
{schema:"uor-r4.73-diagnostic-first-error-movement/1",scope:"diagnostic-only",grade_sha256:$grade_sha,
   physical_replay_members_sha256,checkpoint_aliases,full_native_parity_qualified,
   arms:[.arms[]|arm($stock)]}
