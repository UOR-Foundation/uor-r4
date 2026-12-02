# Usage at the unit root: jq -es --slurpfile old ../ncq-001s/s21b/evidence/one-article.jsonl -f verify.jq evidence/observations.jsonl
def need($ok; $msg): if $ok then . else error($msg) end;
def int: type == "number" and floor == .;
def hex: type == "string" and test("^[0-9a-f]{64}$");
def signed8: type == "array" and length == 8 and all(.[]; int and fabs <= 4294967295);
def events($name): map(select(.event == $name));
def scores: map(.rows[] | .gold_score - .partner_score);
def ori($sign): map(. * $sign) | sort;
def disjoint_articles: [["Adela","Alaric"],["Nathan","Truman"],["Brett","Erica"]];
def pair_ids($names; $swaps):
  [$names[] as $person | $swaps[] as $s | [false,true][] as $r | [$person,$s,$r]];
def certified_pair:
  . as $p | (.rows | map(.gold_score - .partner_score)) as $m
  | need((.rows|length) == 2 and all(.rows[];
      (.gold_score|int and . >= -2147483648 and . <= 2147483647) and
      (.partner_score|int and . >= -2147483648 and . <= 2147483647) and
      (.passage_rank|int and . >= 1) and (.memory_rank|int) and .memory_rank >= .passage_rank and
      (.sparse_mass|int and . >= 0 and . <= 32768)); "invalid score or rank")
  | need(.signed == $m and .interaction_twice == $m[0]+$m[1] and
      .bias_twice == $m[0]-$m[1] and .reciprocal == (all($m[]; .>0)) and
      2*($m|min) == .interaction_twice-(.bias_twice|fabs);
      "paired scores disagree: \($p.arm) \($p.stage) \($p.article)");
def summary:
  . as $r | scores as $m
  | {questions:($m|length), correct:([$m[]|select(.>0)]|length),
     exchanged:([$m[]|select(.<0)]|length), minimum:($m|min), maximum:($m|max),
     reciprocal:([$r[]|select(all(.signed[];.>0))]|length),
     reciprocal_exchanged:([$r[]|select(all(.signed[];.<0))]|length),
     fully_crossed_correct:([$r|group_by(.article)[]|select(all(.[];.reciprocal))]|length),
     fully_crossed_exchanged:([$r|group_by(.article)[]|select(all(.[];all(.signed[];.<0)))]|length),
     passage_rank1:([$r[].rows[]|select(.passage_rank==1)]|length),
     memory_rank1:([$r[].rows[]|select(.memory_rank==1)]|length),
     sparse_positive:([$r[].rows[]|select(.sparse_mass>0)]|length)};
def params: {direction, lr_q8};
def proposal_order: [("worst","interaction") as $d | (128,1024,8192) as $lr | {direction:$d,lr_q8:$lr}];
def fit($arm; $rows; $base; $end; $ep; $start):
  (if $arm=="correct" then 1 else -1 end) as $sign
  | reduce $rows[] as $r
    ({raw:$base, accepted:0, it:0, done:false,weight:$start.before_sha,mom:$start.before_moments};
     (.raw|ori($sign)) as $before
     | need((.done|not) and .it<24 and $r.iteration==.it+1 and $r.true_before==.raw and
         ($r.true_before|signed8) and $before[0]<1024 and $r.weight_before==.weight and $r.moments_before==.mom and
         all(($r.weight_after,$r.moments_after);hex) and (if $r.chosen==null then $r.weight_after==.weight and $r.moments_after==.mom else $r.weight_after!=.weight end);
         "invalid proposal chain or early stop: \($arm) \($r.iteration)")
     | need($r.worst_row==([range(0;8) | select($r.true_before[.] * $sign == $before[0])][0]) and
          ($r.proposals|map(params))==proposal_order and all($r.proposals[];.true_signed|signed8);
         "invalid worst-row tie or proposal enumeration")
     | (reduce $r.proposals[] as $p
           ({key:$before,pick:null,raw:.raw};
            ($p.true_signed|ori($sign)) as $key
            | if $key > .key then {key:$key,pick:($p|params),raw:$p.true_signed} else . end)
       ) as $best
     | need($r.chosen==$best.pick and $r.oriented_min_after==$best.key[0];"selection violates lexicographic tie/order rule")
     | {raw:$best.raw, accepted:(.accepted + (if $best.pick==null then 0 else 1 end)),
        weight:$r.weight_after,mom:$r.moments_after,it:(.it+1), done:($best.pick==null or $best.key[0]>=1024)})
  | need((.done or .it==24 or ($base|ori($sign))[0]>=1024) and
      .raw==$end and .weight==$ep.projection_sha and .accepted==$ep.steps; "endpoint, stop or step count disagrees")
  | {attempts:.it,accepted:.accepted,oriented_min:(.raw|ori($sign))[0]};
# Protect the exact integer identities from silent IEEE-754 rounding. Only the cosine uses a floating diagnostic.
def directional:
  need(all(.[];type=="string" and test("^-?[0-9]+$"));"noninteger gradient operand")
  | with_entries(.value|=tonumber)
  | .correct_sq as $a | .exchanged_sq as $b | .dot as $d
  | need($a>0 and $b>0 and (($a+$b+2*($d|fabs)) < 9007199254740992) and
      .sum_sq>=0 and .difference_sq>=0 and .sum_sq==$a+$b+2*$d and .difference_sq==$a+$b-2*$d;
      "projection squared-norm identity or exact arithmetic range failed")
  | ($d/(($a|sqrt)*($b|sqrt))) as $cos
  | need(($cos|fabs)<=1.000000000000001; "gradient dot exceeds Cauchy bound")
  | $cos;
def historical($all; $archive):
  (disjoint_articles[0:1]) as $train
  | [$all|events("historical_gradient")[] as $g |
      ($archive | map(select(.arm==$g.trajectory and .step==$g.step))) as $old
      | ($all|events("historical_step")|map(select(.trajectory==$g.trajectory and .step==$g.step))) as $h
      | ($all|map(select(.event=="pair" and .arm==$g.trajectory and .stage=="s21b-\($g.step)"))) as $pairs
      | ($pairs | summary) as $summary
      | [$pairs[].rows[].passage_rank] as $ranks
      | need(($old|length)==1 and ($h|length)==1 and $h[0].grade==$old[0].grade and $h[0].hinge==$old[0].hinge and
          $h[0].before_sha==$old[0].prev_parameter_sha and $h[0].after_sha==$old[0].next_parameter_sha and
          $g.state==$h[0].before_sha and all(($h[0].before_moments,$h[0].after_moments);hex) and
          (if $g.step==1 then ($h[0].before_moments==$all[3].before_moments) else
           $h[0].before_moments==($all|events("historical_step")[]|select(.trajectory==$g.trajectory and .step==$g.step-1)|.after_moments) end) and
          ($g.trajectory!="disabled" or ($h[0].before_moments==$h[0].after_moments and $h[0].before_sha==$h[0].after_sha)) and
          all(($g.correct_rival_step,$g.exchanged_rival_step,$g.gold_step,$g.partner_step);int and .>=0) and
          $g.gold_step!=$g.partner_step and $g.correct_rival_step!=$g.gold_step and $g.exchanged_rival_step!=$g.partner_step and
          ($g.correct_rival_step!=$g.exchanged_rival_step or $g.correct_rival_token==$g.exchanged_rival_token) and
          ($pairs|map([.article,.swapped_facts,.reversed]))==pair_ids($train;[false]) and
          ($old[0].grade == {articles:1,questions:4,rank1:$summary.passage_rank1,
            top8:([$ranks[]|select(.<=8)]|length),mean_rank:(($ranks|add)/4),
            reciprocal:$summary.fully_crossed_correct}); "S21b receipt mismatch: \($g.trajectory) \($g.step)")
      | {trajectory:$g.trajectory, step:$g.step, wq:($g.wq|directional),wk:($g.wk|directional),
         same_rival_step:($g.correct_rival_step==$g.exchanged_rival_step),
         same_nonvalue_rival:($g.correct_rival_step==$g.exchanged_rival_step and
           $g.correct_rival_step!=$g.gold_step and $g.correct_rival_step!=$g.partner_step)}]
  | {matched_state_observations:length,cosine_precision:"floating diagnostic from native integer norms/dot",
     all_wq_cosine_range:([.[].wq]|[min,max]),all_wk_cosine_range:([.[].wk]|[min,max]),
     same_rival_entry_steps:([.[]|select(.same_rival_step)]|length),
     same_nonvalue_rival_steps:([.[]|select(.same_nonvalue_rival)]|length),
     by_trajectory:(group_by(.trajectory)|map({trajectory:.[0].trajectory,wq_range:(map(.wq)|[min,max]),wk_range:(map(.wk)|[min,max])}))};
. as $all
| (["correct","exchanged","disabled"]) as $hist_arms
| ["frozen","correct","exchanged"] as $arms
| (disjoint_articles) as $names
| ($all|events("proposal")) as $proposals | ($all|events("endpoint")) as $endpoints
| ($all|events("pair") | map(certified_pair)) as $pairs
| need(($old|length)==13 and ($old[0].grade=={articles:1,mean_rank:5.75,questions:4,rank1:0,reciprocal:0,top8:3});
    "unexpected original S21b receipt")
| need(($all|map(.event)) ==
    ([$hist_arms[] | range(4) | "historical_gradient","pair","pair","historical_step"] + ["historical_checked"]
      + [("correct","exchanged") as $a|($proposals[]|select(.arm==$a)|"proposal"),"endpoint"]
      + [$arms[] | range(12) | "pair"] + ["finished"]);
    "unexpected event order/shape")
| need(([$all[:48][]|if .event=="pair" then [.event,.arm,.stage,.reversed] else [.event,.trajectory,.step] end])==
     [$hist_arms[] as $a|range(1;5) as $s|["historical_gradient",$a,$s],["pair",$a,"s21b-\($s)",false],
      ["pair",$a,"s21b-\($s)",true],["historical_step",$a,$s]]; "historical blocks reordered")
| need(($all|events("historical_gradient")|map([.trajectory,.step])) ==
    [$hist_arms[] as $a|range(1;5)|[$a,.]] and ($endpoints|map(.arm))==["correct","exchanged"]
    and ($proposals|map(.arm))==($proposals|map(.arm)|sort) and
    all($endpoints[];(.steps|int) and (.identical_prompt_steps|int and .>0) and (.sha256|hex) and (.projection_sha|hex)) and
    $endpoints[0].identical_prompt_steps==$endpoints[1].identical_prompt_steps;
    "invalid arm identities or endpoint")
| need(($all[-1].original_sha=="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e")
    and $all[-1].tokenizer_sha=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    "input custody failed")
| ($pairs|map(select(.stage=="fit-end" or .stage=="transfer"))) as $final
| need(($final|map([.arm,.stage,.article,.swapped_facts,.reversed]))==
    [$arms[] as $arm|("fit-end","transfer") as $stage|
     pair_ids((if $stage=="fit-end" then $names[0:1] else $names[1:3] end);[false,true])[] |
     [$arm,$stage]+.]; "endpoint train/dev roster or order differs")
| ($final|map(select(.arm=="frozen" and .stage=="fit-end"))|scores) as $base
| need(all($hist_arms[] as $a | range(1;5) as $s |
        ($pairs|map(select(.arm==$a and .stage=="s21b-\($s)"))|map([.article,.swapped_facts,.reversed]));
        .==pair_ids($names[0:1];[false])) and
    ([$pairs[]|select(.arm=="disabled" and .stage=="s21b-4")|.rows]) ==
    ([$final[]|select(.arm=="frozen" and .stage=="fit-end" and (.swapped_facts|not))|.rows]);
    "historical or frozen score custody failed")
| [$arms[] as $a | ($final|map(select(.arm==$a and .stage=="fit-end"))) as $train
   | {arm:$a, train:($train|summary),transfer:($final|map(select(.arm==$a and .stage=="transfer"))|summary),
      fit:(if $a=="frozen" then null else
        fit($a;($proposals|map(select(.arm==$a)));$base;($train|scores);($endpoints[]|select(.arm==$a));$all[3]) end)}] as $results
| {registered_training_support:($results[0].train.minimum<=0 and $results[1].train.minimum>0 and $results[2].train.maximum<0),
   historical:historical($all;$old),results:$results,original_sha:$all[-1].original_sha,tokenizer_sha:$all[-1].tokenizer_sha}
