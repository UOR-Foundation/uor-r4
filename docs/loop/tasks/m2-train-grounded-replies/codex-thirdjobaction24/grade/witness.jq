include "physical";
include "reference";
include "observations";
include "value";

def expect($condition;$label): need($condition;"deliberate scorer witness failed "+$label);
def scored($w;$g;$p): pass_score($w;$g;$p);
def relabel($p;$steps;$terminal): $p|.steps=$steps|.reply=[$steps[].emitted]|.terminal=$terminal;
def move_to($steps;$start): [$steps|to_entries[] | .value + {index:(.key+$start)}];

($raw[0].rows|INDEX(.id)) as $raws |
[.rows[]|select(.pending=="job")|. as $w |
  $raws[$w.id].passes[0] as $p |
  ($w+{release_action:"stop"}) as $s |
  reconstructed($s) as $g |
  {id:$w.id,released:released_at($s;$p;$g.third.value_start;endpoint($s;"job")),
   exact:scored($s;$g;$p).original_address_exact,terminal:$p.terminal,cap:($p.terminal=="cap"),
   late:scored($s;$g;$p).eos.late,s:$s,p:$p,g:$g}] as $archived |
expect(($archived|length)==32 and all($archived[];.released) and
  ($archived|n(.exact))==4 and ($archived|n(.cap))==16 and ($archived|n(.late))==12;"archived outcomes") |
(first($archived[]|select(.exact))) as {$s,$p,$g} |
($s+{release_action:"home"}) as $h |
reconstructed($h) as $four |
($g.third.period+1) as $at |
($p.steps[-1]) as $old_eos |
move_to($p.steps[$g.home.start:$g.home.period+1]+[$old_eos];$at) as $new_tail |
relabel($p;($p.steps[:$at]+$new_tail);"eos") as $positive |
scored($h;$four;$positive) as $positive_grade |
expect($positive_grade.literal_exact and $positive_grade.original_address_exact and
       $positive_grade.copy.fourth_home.physical_value and $positive_grade.fourth_failure==null and
       all($positive.steps|to_entries[];verify_step($h;$positive;.key;.value));"four complete addressed sentences") |
($four.fourth.value_start) as $bad |
($positive | .steps[$bad].source=$h.sources.job.start |
  .steps[$bad].raw[21]=$h.sources.job.start) as $wrong |
scored($h;$four;$wrong) as $wrong_grade |
expect($h.prompt[$h.sources.job.start]==$h.prompt[$h.sources.home.start] and
       verify_step($h;$wrong;$bad;$wrong.steps[$bad]) and
       $wrong_grade.literal_exact and ($wrong_grade.original_address_exact|not) and
       $wrong_grade.first_wrong_token==null and $wrong_grade.first_wrong_source.offset==$bad and
       $wrong_grade.fourth_failure=="fourth_value_source";"same literal fourth token at wrong original address") |
(scored($h;$four;$p)) as $early |
expect($early.eos.early and $early.first_wrong_token.offset==$at and
       ($early.literal_exact|not) and $early.fourth_failure=="fourth_opening";"valid early EOS") |
scored($s;$g;$positive) as $late |
expect($late.eos.late and $late.first_wrong_token.offset==$at and ($late.literal_exact|not);"valid late EOS") |
scored($s;$g;relabel($p;$p.steps[:$at];"cap")) as $cap |
expect($cap.boundary.kind=="cap" and $cap.boundary.third_release and
       ($cap.boundary.decision_attempted|not) and $cap.eos.missing and ($cap.literal_exact|not);"verified release without decision at cap") |
scored($s;$g;relabel($p;$p.steps[:$at-1];"cap")) as $unreached |
expect($unreached.boundary.kind=="unreached" and ($unreached.boundary.third_release|not) and
       $unreached.eos.missing;"cap before release") |
scored($s;$g;($p|.steps[$at-1].release_armed=false)) as $false_release |
expect($false_release.literal_exact and ($false_release.boundary.third_release|not) and
       $false_release.boundary.kind=="unreached";"literal success cannot authenticate a false release") |
scored($s;$g;($p|.steps[-1].source=$p.steps[-2].source)) as $fake_eos |
expect($fake_eos.eos.missing and ($fake_eos.literal_exact|not);"EOS token with non-EOS provenance") |
{archive:{issued:($archived|length),release:($archived|n(.released)),exact:($archived|n(.exact)),
          cap:($archived|n(.cap)),late:($archived|n(.late))},
 fixture:$s.id,witnesses:["four_full_source_correct_sentences","equal_token_wrong_fourth_address","early_true_eos",
   "late_true_eos","cap_at_release","unreached_at_cap","false_release","false_eos"],
 evidence:{correct:($positive_grade|{literal_exact,original_address_exact,eos,fourth_failure}),
  wrong:($wrong_grade|{literal_exact,original_address_exact,first_wrong_source,fourth_failure}),
  early:$early.eos,late:$late.eos,at_cap:$cap.boundary.kind,unreached:$unreached.boundary.kind}}
