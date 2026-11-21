include "common";

def states: ["baseline","nothing","home"];
def state_grade($intent;$state):
  if $state=="baseline" then "baseline"
  elif ($intent=="stop")==($state=="nothing") then "correct"
  else "swapped" end;
def numeric_score($g;$reply):
  $g.gold as $gold | $g.boundary as $k |
  first_difference($reply;$gold) as $first |
  ($reply[:$k]==$gold[:$k]) as $through |
  {reply:$reply,first:$first,exact:($first==null),
   phase:(if $first==null then "exact" elif $first<$k then "first_sentence"
          elif $first==$k then "after_period" else "later_in_reply" end),
   expected:(if $first==null then null else $gold[$first] end),
   actual:(if $first==null then null else $reply[$first] end),
   through_period:$through,boundary_actual:$reply[$k],
   boundary_correct:($through and $reply[$k]==$gold[$k]),
   through_text:($reply[:($gold|length)-1]==$gold[:-1]),ended_eos:($reply[-1]==1)};
def reference($g;$m;$source;$dispatch):
  ($g.boundary) as $k | $g.gold as $gold |
  require($g.id==$m.id and $g.pair_id==$m.pair_id and $g.intent==$m.intent and
       $g.job==$m.job_value and $g.home==$m.home_value and $g.wording==$m.wording and
       $g.answer==$m.answer and
       $g.answer==(" Your job is "+$g.job+"."+
          (if $g.intent=="continue" then " You live in "+$g.home+"." else "" end)) and
       valid_gold($gold) and ($k|is_u32) and $k>3 and $k<($gold|length) and $gold[$k-1]==16
       and $g.boundary_expected==$gold[$k] and
       (if $g.intent=="stop" then $gold[$k:]==[1]
        else $gold[$k:$k+3]==[617,2097,315] and $gold[-2]==16 end) and
       (if $dispatch==null then ($g.reached|not)
        else $g.reached and
             $dispatch.prompt[$dispatch.job_entry_start:$dispatch.job_entry_start+$k-3]==$gold[3:$k] and
             (if $g.intent=="continue" then
                $dispatch.prompt[$source.home_entry_start:$source.home_value_end+1]==$gold[$k+3:-1]
              else true end) end); "reference text or address changed \($g.id)");
def clean: del(.text,.expected_piece,.actual_piece);
def sourced_span($trace;$source):
  if $trace.passes[-1].home_entry==null then null
  else
    ([$source.home_entry_start | range(.;$source.home_value_end+1)]) as $expected |
    ($expected|length) as $len |
    $trace.passes[-1].suffix as $suffix |
    ([$suffix[:$len][].source]) as $used |
    {expected_value_and_period:$expected,actual_value_and_period:$used,
     complete:($expected==$used),
     next_after_entry:$suffix[1],
     after_expected_period_offset:(if $suffix[$len-1].emitted==16 then $suffix[$len] else null end)}
  end;
def details($g;$trace;$source):
  numeric_score($g;$trace.reply) + {terminal:$trace.passes[-1].terminal,
    entry:$trace.passes[-1].home_entry,pass_count:($trace.passes|length),
    suffix:$trace.passes[-1].suffix,home_source_span:sourced_span($trace;$source)};
def audit_row($g;$r;$a;$m;$source;$dispatch):
  reference($g;$m;$source;$dispatch) |
  require(($g|del(.baseline,.correct,.swapped))==($r|del(.baseline,.correct,.swapped)) and
      $g.reached==($a!=null); "grade references or reach changed \($g.id)") |
  {id:$g.id,intent:$g.intent,pair_id:$g.pair_id,wording:$g.wording,reached:$g.reached,
   home_slot:(if $g.intent=="continue" then $g.boundary+3 else null end),
   gold:$g.gold,
   states:
     (if ($g.reached|not) then null
      else
        require($g.correct_state==(if $g.intent=="stop" then "nothing" else "home" end)
            and $g.swapped_state==(if $g.intent=="stop" then "home" else "nothing" end);
            "incorrect supplied state mapping \($g.id)") |
        reduce states[] as $s ({};
          state_grade($g.intent;$s) as $name |
          details($g;$a.arms[$s].inherited;$source) as $old |
          details($g;$a.arms[$s].rebase;$source) as $new |
          require(($old|del(.terminal,.entry,.pass_count,.suffix,.home_source_span))==($g[$name]|clean) and
                  ($new|del(.terminal,.entry,.pass_count,.suffix,.home_source_span))==($r[$name]|clean);
              "numeric grade mismatch \($g.id)/\($s)") |
          .[$s]={inherited:$old,rebase:$new,
             first_changed_token:first_difference($old.reply;$new.reply)})
      end)};
def summarize_state($rows;$state):
  [$rows[].states[$state]] |
  {inherited_exact:([.[]|select(.inherited.exact)]|length),
   rebase_exact:([.[]|select(.rebase.exact)]|length),
   inherited_full_text:([.[]|select(.inherited.through_text)]|length),
   rebase_full_text:([.[]|select(.rebase.through_text)]|length),
   rebase_complete_current_source:([.[]|select(.rebase.home_source_span.complete)]|length),
   rebase_next_step_ladder_no_source:([.[]|select(
      .rebase.entry.rebased and .rebase.home_source_span.next_after_entry.kind==2 and
      .rebase.home_source_span.next_after_entry.source==null)]|length),
   rebase_after_expected_period:([.[] | select(.rebase.entry.rebased)
     | .rebase.home_source_span.after_expected_period_offset
     | select(.!=null) | {emitted,source,kind,entry}] | group_by(.)|map({decision:.[0],rows:length})),
   gains:([.[]|select((.inherited.exact|not) and .rebase.exact)]|length),
   regressions:([.[]|select(.inherited.exact and (.rebase.exact|not))]|length),
   changed_reply:([.[]|select(.first_changed_token!=null)]|length),
   inherited_opener:([.[]|select(.inherited.entry!=null)]|length),
   rebase_opener:([.[]|select(.rebase.entry!=null)]|length),
   rebased:([.[]|select(.rebase.entry.rebased)]|length),
   emitted_same_id_at_different_address:([.[]|select(.rebase.entry.rebased and
       .rebase.entry.inherited_token==.rebase.entry.actual_token and
       .rebase.entry.inherited_source!=.rebase.entry.actual_source)]|length),
   inherited_first_wrong:([.[].inherited|[.phase,.expected,.actual]]|group_by(.)|map({error:.[0],rows:length})),
   rebase_first_wrong:([.[].rebase|[.phase,.expected,.actual]]|group_by(.)|map({error:.[0],rows:length}))};
def exact_pair($pairs;$variant;$policy):
  [$pairs[]|select(all(.[]; . as $r |
      (if $variant=="primary" or $r.intent=="continue" then "baseline" else "nothing" end) as $s |
      $r.states[$s][$policy].exact))]|length;

only_document("inherited grades";$inherited).rows as $g |
only_document("rebase grades";$rebase).rows as $r |
only_document("causal";$audit).rows as $a |
only_document("manifest";$manifest) as $m |
only_document("home spans";$spans) as $s |
only_document("dispatch";$dispatch).rows as $d |
([$g[].id]|sort) as $ids |
([$g[]|select(.reached)|.id]|sort) as $reached |
require(($ids|length)==128 and $ids==($ids|unique) and $ids==([$m[].id]|sort)
   and $ids==([$r[].id]|sort) and $reached==([$a[].id]|sort) and $reached==([$d[].id]|sort)
   and $reached==([$s[].id]|sort); "incomplete grade and trace identities") |
(INDEX($r[];.id)) as $r | (INDEX($a[];.id)) as $a | (INDEX($m[];.id)) as $m |
(INDEX($s[];.id)) as $s | (INDEX($d[];.id)) as $d |
[$g[] | . as $g | audit_row($g;$r[$g.id];$a[$g.id];$m[$g.id];$s[$g.id];$d[$g.id])] as $rows |
($rows|group_by(.pair_id)) as $pairs |
require(($pairs|length)==64 and all($pairs[]; length==2 and
   (map(.intent)|sort)==["continue","stop"] and .[0].reached==.[1].reached and
   .[0].wording==.[1].wording and $m[.[0].id].job_value==$m[.[1].id].job_value and
   $m[.[0].id].home_value==$m[.[1].id].home_value); "invalid matched grading pair") |
{attempted:($ids|length),reached:($reached|length),pairs:($pairs|length),
 reached_pairs:([$pairs[]|select(.[0].reached)]|length),
 by_state:(reduce ("stop","continue") as $intent ({}; [$rows[]|select(.intent==$intent and .reached)] as $rows |
   .[$intent]=(reduce states[] as $s ({};.[$s]=summarize_state($rows;$s))))),
 pair_exact:(reduce ("primary","mixed") as $variant ({}; .[$variant]=
   {inherited:exact_pair($pairs;$variant;"inherited"),rebase:exact_pair($pairs;$variant;"rebase")})),
 rows:$rows}
