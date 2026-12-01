# Deterministic reconstruction of every expected credit opportunity.
def check($ok; $why): if $ok then . else error($why) end;
def sum_field(f): map(f)|add;
[range(1;3) as $pass | $schedule[] as $p | ["a","b"][] as $side
 | ["aligned","exchanged"][] as $arm
 | {pass:$pass,pair_id:$p.pair_id,side:$side,arm:$arm,case_id:$p[$side].case_id,
    target:($p[if $arm=="aligned" then $side elif $side=="a" then "b" else "a" end].source)}] as $expected
| check(($steps|length)==($expected|length) and ($schedule|length)==123 and ($steps|length)==984;
        "missing fit credit opportunities")
| check(all(range(0;984); . as $i | ($steps[$i] | {pass,pair_id,side,arm,case_id,target})==$expected[$i]);
        "training order or target differs from frozen A/B schedule")
| check(all($steps[]; (.changed_gate_words>0)==.accepted and
            (.gate_before_sha256!=.gate_after_sha256)==.accepted and
            (.candidate_loss<.loss_before)==.accepted);
        "acceptance or gate bytes disagree with loss")
| [$steps|group_by(.arm)[] | . as $arm | $arm[0].arm as $name
   | check($arm[0].gate_before_sha256==$manifest.gates.frozen and
           $arm[-1].gate_after_sha256==$manifest.gates[$name] and
           all(range(1;($arm|length)); . as $i | $arm[$i].gate_before_sha256==$arm[$i-1].gate_after_sha256);
           "broken gate chain")
   | {arm:$name,attempted:length,accepted:(map(select(.accepted))|length),
      changed_gate_word_updates:sum_field(.changed_gate_words),
      native_hinge_before_updates:sum_field(.loss_before),
      native_hinge_after_accepted_updates:sum_field(if .accepted then .candidate_loss else .loss_before end),
      sum_candidate_hinge:sum_field(.candidate_loss),
      candidate_loss_increases:(map(select(.candidate_loss>.loss_before))|length),
      changed_query_picks:(map(select(.pick_before!=.pick_after and .accepted))|length),
      pass:[group_by(.pass)[]|{pass:.[0].pass,accepted:(map(select(.accepted))|length)}]}]
