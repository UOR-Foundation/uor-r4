first(.[] | select(.id=="006a4d453df188d4efa0685dc2c25c5cf30514a2d01956c410b21b0cb506ac4b")) as $base
| $base.turns[0] as $first
| $base.turns[1] as $second
| ("I currently live in " + $base.home_value + ".") as $declaration
| ($second | split($declaration + " ")) as $regions
| if ($regions | length) != 2 then error("finite source lacks an exact declaration") else . end
| ($regions | join("")) as $without
| ($base.conditions.clauses[1].spans.clause + " ") as $second_clause
| ($without | split($second_clause)) as $clause_regions
| if ($clause_regions | length) != 2 then error("finite source lacks the second clause") else . end
| def probe($name;$u1;$u2;$status;$count;$value;$wrong):
    {id:("finite-"+$name),turns:[$u1,$u2],status:$status,count:$count,value:$value,wrong:$wrong};
[
  probe("canonical";$first;$second;"accepted";1;$base.home_value;"wrong_address"),
  probe("first_sentence";$first;($declaration+" "+$without);"accepted";1;$base.home_value;"wrong_address"),
  probe("between_clauses";$first;($clause_regions[0]+$declaration+" "+$second_clause+$clause_regions[1]);
        "accepted";1;$base.home_value;"wrong_address"),
  probe("after_question";$first;($without+" "+$declaration);"accepted";1;$base.home_value;"wrong_address"),
  probe("replacement_same_first";$first;($second|sub($declaration;"I currently live in quiet marble landing."));
        "accepted";1;"quiet marble landing";"wrong_address"),
  probe("rival_unavailable";$first;($second|sub($declaration;"I currently live in old basalt annex."));
        "accepted";1;"old basalt annex";"rival_unavailable"),
  probe("embedded_foil_and_real";$first;("The note says I currently live in the sample house. "+$second);
        "accepted";1;$base.home_value;"wrong_address"),
  probe("missing_current";$first;$without;"missing";0;null;"missing"),
  probe("earlier_assistant_mention";$first;"What place did the previous reply say I live in?";
        "missing";0;null;"missing"),
  probe("embedded_declaration";$first;("The note says "+$declaration+" "+$without);"missing";0;null;"missing"),
  probe("second_person_mention";$first;($second|sub($declaration;("You currently live in "+$base.home_value+".")));
        "missing";0;null;"missing"),
  probe("genuine_paraphrase";$first;($second|sub($declaration;("I now live in "+$base.home_value+".")));
        "missing";0;null;"missing"),
  probe("question_mark";$first;($second|sub($declaration;("I currently live in "+$base.home_value+"?")));
        "missing";0;null;"missing"),
  probe("unterminated_declaration";$first;($without+" I currently live in "+$base.home_value);
        "missing";0;null;"missing"),
  probe("empty_declaration";$first;($second|sub($declaration;"I currently live in."));
        "missing";0;null;"missing"),
  probe("ambiguous_same";$first;($declaration+" "+$second);"ambiguous";2;null;"ambiguous"),
  probe("ambiguous_distinct";$first;("I currently live in quiet marble landing. "+$second);
        "ambiguous";2;null;"ambiguous")
]
