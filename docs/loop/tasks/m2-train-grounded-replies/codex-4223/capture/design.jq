def need($ok; $why): if $ok then . else error($why) end;
def cells(key): group_by(key) | map({key:(.[0]|key),rows:length});
def positives: map(select(.conditions.positive));
def negatives: map(select(.conditions.positive|not));
def sentence($index):
    [
      .opener,
      (if .conditions.mention_order=="foil_first" then [.foil.text,.home.text]
       elif .conditions.mention_order=="home_first" then [.home.text,.foil.text]
       elif .conditions.mention_order=="home_only" then [.home.text]
       else [.foil.text] end)[],
      .command,.neutral,.terminal_text,.question
    ][$index];
def label_ok:
    .conditions as $c
    | (.id == $c.id and .terminal_action == $c.terminal_action and
       .turns[0] == ("My current job is "+.job_value+".") and
       .turns[1] == ([range(0; 7) as $i | sentence($i) | select(. != null)]|join(" ")) and
       ($c.home_position == null and .home == null and .home_value == null and $c.assertion == "none" and ($c.positive|not) or
        $c.home_position != null and .home.kind == "assertion" and .home.punctuation == "." and
          .home.value == .home_value and ($c.home_position as $i | sentence($i)) == .home.text and $c.positive) and
       ($c.foil_position == null and .foil == null and .foil_value == null and $c.competitor == "none" or
        $c.foil_position != null and .foil.kind == $c.competitor and .foil.value == .foil_value and
          ($c.foil_position as $i | sentence($i)) == .foil.text and .foil_value != .home_value and
          (if $c.competitor=="negation" then .foil.punctuation=="." and (.foil.head|contains(" not "))
           else .foil.punctuation=="?" end)) and
       ($c.competitor!="question" or .foil.head=="I currently live in") and
       ($c.assertion!="canonical" or .home.head=="I currently live in") and
       ($c.assertion!="now" or .home.head=="I now live in") and
       ($c.assertion!="bare" or .home.head=="I live in") and
       ($c.assertion!="my_home" or .home.head=="My home is") and
       ($c.held == ($c.assertion=="held")) and
       (.owed == ($c.effective_decision == true)));
need(length==224 and (map(.id)|unique|length)==224 and all(.[];label_ok); "manifest provenance or semantic label")
| need((positives|length)==200 and (negatives|length)==24; "positive and negative census")
| need((positives|cells([.conditions.fact_id,.conditions.assertion,.conditions.competitor,.conditions.mention_order,.terminal_action])|
   length==200 and all(.[];.rows==1)); "positive design repeats or omits a cell")
| need((positives|cells(.conditions.assertion)| map([.key,.rows])) ==
      [["bare",40],["canonical",40],["held",40],["my_home",40],["now",40]]; "assertion counts")
| need((positives|cells([.conditions.competitor,.conditions.mention_order])|map([.key,.rows])) ==
      [[["negation","foil_first"],40],[["negation","home_first"],40],[["none","home_only"],40],
       [["question","foil_first"],40],[["question","home_first"],40]]; "competitor or order counts")
| need((negatives|cells([.conditions.competitor,.conditions.mention_order])|map([.key,.rows])) ==
      [[["inverted_question","foil_only"],8],[["negation","foil_only"],8],
       [["question","foil_only"],8]]; "abstention cells")
| need((group_by(.conditions.terminal_pair)|length==112 and all(.[];length==2 and
    (map(.terminal_action)|sort)==["home","stop"] and
    (map(del(.id,.turns[1],.conditions.id,.conditions.terminal_action,.terminal_action,.terminal_text))|unique|length)==1));
    "terminal pairs change facts, commands, histories or competitors")
| {all_rows:length,positives:(positives|length),negatives:(negatives|length),
   terminal_pairs:(map(.conditions.terminal_pair)|unique|length),
   strata:cells([.conditions.positive,.conditions.assertion,.conditions.competitor,.conditions.mention_order,.terminal_action])}
