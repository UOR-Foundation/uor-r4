include "common";

def coordinates: {index, ahead, incoming_cursor, lookup_cursor, history, original_forms, empty_read, reads};
def lookup_matches($restore;$w):
  ($restore.rows | any(.[];
    .present and .form==$w.form and .history==$w.history and .tail==$w.tail and .empty==$w.empty and
    any(.entries[]; .status=="qualified" and .entry==$w.entry and .token==$w.token and .source==$w.source)));
def observed($row;$token;$outcome;$state):
  $row.third_period as $r | ($r.state_lookup // $r.original_lookup) as $q |
  require($r.actual_token==$token and $q.outcome==$outcome and $q.state==$state and
    ($q|coordinates)==($r.original_lookup|coordinates) and
    ($r.actual_source==null) and
    (if $outcome=="form" then $q.winner.token==$token and lookup_matches($q;$q.winner)
      else $q.winner==null end); "finite native selection did not replay \($r.policy)/\($row.fixture)");

[.[]|select(.fixture=="third_period_one_lookup")] as $d |
[.[]|select(.fixture=="third_period_stored_and_collision")] as $c |
require(($d|length)==5 and ($c|length)==4; "finite fixture count differs") |
INDEX($d[];.third_period.policy) as $d | INDEX($c[];.third_period.policy) as $c |
observed($d.native;1100;"form";"neutral") |
observed($d["stored-nothing"];777;"ladder";"nothing") |
observed($d["stored-home"];777;"ladder";"home") |
observed($d["populated-nothing"];1;"form";"nothing") |
observed($d["populated-home"];617;"form";"home") |
observed($c["stored-nothing"];1;"form";"nothing") |
observed($c["stored-home"];617;"form";"home") |
observed($c["populated-nothing"];1;"form";"nothing") |
observed($c["populated-home"];617;"form";"home") |
require(all($d[]; .third_period.original_lookup==$d.native.third_period.original_lookup and
    .third_period.original_lookup.index==15 and .restore_raw[14]==2 and
    (.restore_raw|length)==23 and .restore_raw[6:14]==.third_period.original_lookup.history and
    .restore_raw[21:23]==[4294967295,.third_period.actual_token]) and
    $d.native.third_period.state_lookup==null and
    any($d["stored-nothing"].third_period.state_lookup.rows[].entries[]; .status=="rejected_non_eos" and .token==1100) and
    all($d["stored-home"].third_period.state_lookup.rows[]; .form==1553 and (.present|not)) and
    $d["populated-nothing"].terminal=="eos" and $d["populated-nothing"].next_raw==null and
    $d["populated-home"].next_raw[2]==9 and $d["populated-home"].next_raw[21:23]==[4294967295,2097];
    "invalid-state rejection, EOS or post-lookup form restoration differs") |
reduce [[$d,"installed"],[$c,"collision"]][] as $case (. ;
  $case[0]["populated-nothing"].third_period.placements as $nothing |
  $case[0]["populated-home"].third_period.placements as $home |
  require($nothing==$home and ($home|map(.status)|unique)==[$case[1]] and
    ($home|map(.entry))==[[1,0,0,0,1],[1,0,0,0,617]] and
    ($home|map(.right,.wrong))==[2,0,2,0] and ($home|map(.form))==[1223,1553];
    "matched finite placements or collision protection differs")) |
{records:9, native:1100, native_ladder_after_rejection:777, installed_eos:1,
 installed_home_opener:617, restored_successor_form:9, collision_rows_preserved:2}
