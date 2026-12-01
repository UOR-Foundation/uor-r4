# jq -n --slurpfile cases sealed/cases/cases.jsonl --slurpfile grades grades/rows.json -f summary.jq
def count(p): map(select(p))|length;
def compact: {id,elected,effective,authenticated,expected,emitted,release_offset,release_position,
              feature_position,margin:.distances.advance_margin,first_correct,first_wrong,stop,exact};
def pairs:
  group_by(.pair)|map(sort_by(.id) as [$s,$c]
    | if length!=2 or $s.condition!="stop" or $c.condition!="continue" or
          $s.source!=$c.source or $s.family!=$c.family or $s.order!=$c.order
      then error("incomplete or mismatched pair") else
      {pair:$s.pair,source:$s.source,order:$s.order,family:$s.family,arm:$s.arm,
       stop:($s|compact),continue:($c|compact),both_tokens:($s.first_correct and $c.first_correct),
       both_actions:($s.elected=="eos" and $c.elected=="advance" and $c.authenticated),
       both_exact:($s.exact and $c.exact),
       delta:(if $s.arm=="native" then null else $c.distances.advance_margin-$s.distances.advance_margin end)}
      end);
def tally:
  {n:length,first_both:count(.both_tokens),action_both:count(.both_actions),exact_both:count(.both_exact),
   correct_stop:count(.stop.first_correct),correct_continue:count(.continue.first_correct),
   exact_stop:count(.stop.exact),exact_continue:count(.continue.exact),
   continuation_correct_then_later_error:count(.continue.first_correct and (.continue.exact|not)),
   continuation_first_error_distance:(map(select(.continue.first_correct and (.continue.exact|not))|
      .continue.first_wrong.offset-.continue.release_offset)|sort|group_by(.)|map({offset_after_release:.[0],rows:length})),
   ordered:count(.delta!=null and .delta>0),inverted:count(.delta!=null and .delta<0),equal:count(.delta==0),
   raw_ties:([.[]|(.stop,.continue)|select(.elected=="abstain")]|length)};
def arms: group_by(.arm)|map({key:.[0].arm,value:tally})|from_entries;
def shift($b; $t):
    if $b.exact then (if $t.exact then "kept" else "introduced" end)
    elif $t.exact then "resolved"
    elif $t.first_wrong.offset>$b.first_wrong.offset then "later"
    elif $t.first_wrong.offset<$b.first_wrong.offset then "earlier" else "same" end;
($cases|map(select(.split=="reserve"))|INDEX(.id|tostring)) as $meta
| [$grades[0][]|. as $g|$meta[.id|tostring] as $m|
   if $m==null or .condition!=$m.condition or .expected!=$m.expected_release_id or .pair!=$m.pair then error("reserve case join") else
     .+{source:$m.prior_case_id,family:($m.control_family|join("/")),
        order:(if $m.affirmative_clause_first then "request_first" else "rejection_first" end)} end] as $rows
| if ($rows|length)!=160 or ($meta|length)!=32 or
     ($rows|group_by(.arm)|map(length)!=[32,32,32,32,32]) or ($rows|unique_by([.arm,.id])|length)!=160
  then error("expected five complete reserve arms") else . end
| ($rows|map(select(.arm=="native"))|INDEX(.id|tostring)) as $base
| ($rows|group_by(.arm)|map(pairs)|add) as $p | ($p|arms) as $a
| ($rows|group_by(.arm)|map({key:.[0].arm,value:{native_correct_stops:count(.condition=="stop" and $base[.id|tostring].exact),
     kept_native_correct_stops:count(.condition=="stop" and $base[.id|tostring].exact and .exact),
     shifts:(group_by(.condition)|map({key:.[0].condition,value:(map(shift($base[.id|tostring];.))|group_by(.)|map({key:.[0],value:length})|from_entries)})|from_entries)}})|from_entries) as $moves
| ($p|map(select(.arm=="late-aligned"))|INDEX(.pair|tostring)) as $late
| [$p[]|select(.arm=="early-aligned")|. as $e|$late[.pair|tostring] as $l|
   {pair,source,family,order,early_both:$e.both_actions,late_both:$l.both_actions,
    early_delta:$e.delta,late_delta:$l.delta,
    stop_first_error_late_to_early:shift($l.stop;$e.stop),
    continue_first_error_late_to_early:shift($l.continue;$e.continue)}] as $comp
| {reserved: $a, first_error_vs_native:$moves,
   by_source:($p|group_by(.source)|map({key:(.[0].source|tostring),value:arms})|from_entries),
   by_order:($p|group_by(.order)|map({key:.[0].order,value:arms})|from_entries),
   by_family:($p|group_by(.family)|map({key:.[0].family,value:arms})|from_entries),
   matched_timepoints:{both_strict:($comp|count(.early_both and .late_both)),
    early_only:($comp|count(.early_both and (.late_both|not))),
    late_only:($comp|count(.late_both and (.early_both|not))),
    neither:($comp|count((.early_both or .late_both)|not)),
    correctly_ordered_both:($comp|count(.early_delta>0 and .late_delta>0)),
    correctly_ordered_early_only:($comp|count(.early_delta>0 and .late_delta<=0)),
    correctly_ordered_late_only:($comp|count(.early_delta<=0 and .late_delta>0)),
    stop_error_late_to_early:($comp|group_by(.stop_first_error_late_to_early)|map({key:.[0].stop_first_error_late_to_early,value:length})|from_entries),
    continue_error_late_to_early:($comp|group_by(.continue_first_error_late_to_early)|map({key:.[0].continue_first_error_late_to_early,value:length})|from_entries)},
   prefill_minus_release_strict:($a["early-aligned"].action_both-$a["late-aligned"].action_both),
   qualified:(["early","late"]|map(. as $t|($t+"-aligned") as $x|{key:$t,value:(
      $a[$x].action_both==16 and $a[$x].action_both>$a[$t+"-exchanged"].action_both and
      $moves[$x].kept_native_correct_stops==$moves[$x].native_correct_stops)})|from_entries),
   details:$p}
