# Recompute grades from independent reference IDs and the audited retained replies.
include "common";

def arms: ["baseline","signal","forced"];
def score_release($trace;$reference):
  $trace.reply as $reply | $reference.gold as $gold | $reference.boundary as $k |
  first_difference($reply;$gold) as $first |
  ($reply[:$k]==$gold[:$k]) as $through_period |
  {reply:$reply, first:$first, exact:($first==null),
   phase:(if $first==null then "exact"
          elif $first<$k then "first_sentence"
          elif $first==$k then "after_period"
          else "later_in_reply" end),
   expected:(if $first==null then null else $gold[$first] end),
   actual:(if $first==null then null else $reply[$first] end),
   through_period:$through_period, boundary_actual:$reply[$k],
   boundary_correct:($through_period and $reply[$k]==$gold[$k]),
   through_text:($reply[:($gold|length)-1]==$gold[:-1]),
   ended_eos:($reply[-1]==1)};
def grader_fields: del(.text,.expected_piece,.actual_piece);
def validate_row($row;$p;$audit):
  ($row.boundary) as $k | $row.gold as $gold |
  require(valid_gold($gold) and ($k|is_u32) and $k>0 and $k<($gold|length)
          and $gold[$k-1]==16 and $row.boundary_expected==$gold[$k]
          and $row.answer == (" Your job is " + $row.job + "."
              + (if $row.intent=="continue" then " You live in " + $row.home + "." else "" end))
          and ($row.intent=="stop" or $row.intent=="continue")
          and (if $row.intent=="stop" then $k==($gold|length)-1
                  else $k<($gold|length)-2 and $gold[-2]==16 end);
          "invalid reference or sentence distinction \($row.id)") |
  if $row.reached|not then
    require($p==null and $audit==null; "trace present for unreached \($row.id)") |
    $row
  else
    require($p!=null and $audit!=null; "no trace audit for reached \($row.id)") |
    reduce arms[] as $arm ($row;
      score_release($p[$arm];$row) as $score |
      require($score==($row[$arm]|grader_fields); "grade mismatch \($row.id)/\($arm)") |
      .[$arm] |= . + {release:$audit.arms[$arm][-1].events,
                      release_exhaustion:($audit.arms[$arm][-1].exhaustion | select(.release_pending) // null),
                      terminal:$audit.arms[$arm][-1].terminal})
  end;
def metric($rows;$arm):
  {before_period_error:([$rows[] | select(.[$arm].phase=="first_sentence")]|length),
   through_period:([$rows[] | select(.[$arm].through_period)]|length),
   first_error_at_boundary:([$rows[] | select(.[$arm].phase=="after_period")]|length),
   boundary_correct:([$rows[] | select(.[$arm].boundary_correct)]|length),
   later_error:([$rows[] | select(.[$arm].phase=="later_in_reply")]|length),
   through_text:([$rows[] | select(.[$arm].through_text)]|length),
   exact:([$rows[] | select(.[$arm].exact)]|length),
   eos_proposed_and_emitted_at_release:([$rows[].[$arm].release[] |
      select(.decision.proposal_token==1 and .decision.emitted==1 and (.substituted|not))]|length),
   eos_substituted_at_release:([$rows[].[$arm].release[]|select(.substituted)]|length),
   lookup_source_suppressed:([$rows[].[$arm].release[]|select(.source_suppressed)]|length),
   native_proposal_changed:([$rows[].[$arm].release[]|select(.native_proposal_changed)]|length),
   native_proposal_changed_same_token:([$rows[].[$arm].release[]|
       select(.native_proposal_changed and .same_proposed_token)]|length),
   exhausted_at_release:([$rows[]|select(.[$arm].release_exhaustion!=null)]|length),
   terminal:($rows|map(.[$arm].terminal)|group_by(.)|map({key:.[0],value:length})|from_entries)};

only_document("grades";$grades).rows as $grades_rows |
only_document("causal audit";$audit).rows as $checks |
only_document("predictions";$predictions) as $preds |
([$grades_rows[]|select(.reached)|.id]|sort) as $ids |
require($ids==([$checks[].id]|sort) and $ids==([$preds[].id]|sort)
        and ([$grades_rows[].id]|length)==([$grades_rows[].id]|unique|length);
        "cohort identities differ") |
(INDEX($checks[];.id)) as $checked |
(INDEX($preds[];.id)) as $p |
[$grades_rows[] as $g | validate_row($g;$p[$g.id];$checked[$g.id])] as $rows |
($rows | group_by(.pair_id)) as $pairs |
require(all($pairs[];
          length==2 and (map(.intent)|sort)==["continue","stop"]
          and .[0].job==.[1].job and .[0].home==.[1].home and .[0].reached==.[1].reached
          and .[0].boundary==.[1].boundary and .[0].gold[:.[0].boundary]==.[1].gold[:.[1].boundary]);
          "invalid matched grading pair") |
{attempted:($rows|length), reached:($ids|length), pairs:($pairs|length),
 reached_pairs:([$pairs[]|select(.[0].reached)]|length),
 paired_exact:(reduce arms[] as $arm ({}; .[$arm]=([$pairs[]|select(all(.[];.[$arm].exact))]|length))),
 classes:(reduce ("stop","continue") as $intent ({};
   [$rows[]|select(.intent==$intent and .reached)] as $reached |
   .[$intent]={attempted:([$rows[]|select(.intent==$intent)]|length),reached:($reached|length),
               arms:(reduce arms[] as $arm ({};.[$arm]=metric($reached;$arm)))})),
 rows:$rows}
