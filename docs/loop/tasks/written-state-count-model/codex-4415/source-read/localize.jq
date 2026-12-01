# Detached analysis of the single article whose two questions share their
# four-ID reference prefix. All trace fields come from the archived zero head.
def require($ok; $why): if $ok then . else error($why) end;
require(length == 12; "wrong packet size") |
group_by(.pair_id) | require(length == 2; "wrong article count") |
map(select(map(.target_ids[0:4])|unique|length == 1)) |
require(length == 1; "shared-prefix article ambiguous") | .[0] |
require(length == 6 and (map([.edition,.question_slot])|unique|length)==6; "incomplete article") |
map(. as $row |
    .trace as $t | .prompt_ids + .target_ids[0:4] as $h |
    require($t.context_tokens == ($h|length); "prefix boundary differs") |
    [$h|range(1;length-1) as $i | select(($h[$i-1] == $h[-2]) and ($h[$i] == $h[-1])) |
       {position:$i, successor_position:($i+1), successor:.[$i+1]}] as $sites |
    require(($sites|length) == 2 and $t.pick_ties == 2 and $t.pick_distance == 0; "zero-distance tie not identified") |
    require($t.pick_pos == $sites[1].position and $t.pick_successor == $sites[1].successor and
            $row.greedy == $t.pick_successor; "source/decision trace differs") |
    require($sites[0].successor != $sites[1].successor; "indistinguishable successors") |
    {edition,question_slot,prior_elected:$row.greedy,correct_digit:.target_ids[4],
     source_positions:($sites|map(.successor_position)),source_ids:($sites|map(.successor)),
     matched_predecessors:$h[-2:],ties:$t.pick_ties,role_choice:$t.s4_role_choice,
     role_scores:$t.s4_role_scores}) |
sort_by(.edition,.question_slot) |
require(all(.[];.question_slot == 0 or .question_slot == 1); "invalid question slot") |
require(all(group_by(.edition)[]; (map(.source_positions)|unique|length)==1 and
                                   (map(.source_ids)|unique|length)==1); "passage sites differ across questions") |
{rows:.,native_source_correct:(map(select(.prior_elected==.correct_digit))|length),
 gold_site_successor_correct:(map(select(.source_ids[.question_slot]==.correct_digit))|length),
 swapped_site_successor_correct:(map(select(.source_ids[1-.question_slot]==.correct_digit))|length),
 distinct_questions_sharing_both_route_scores:(group_by(.edition)|map(select(.[0].role_scores == .[1].role_scores))|length)}
