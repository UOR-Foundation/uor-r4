# Detached diagnostic on complete signed fit references. Every prefix includes
# its actual preceding reference IDs. Ordinary free-running scores are separate.
def require($p;$m): if $p then . else error($m) end;
def counts:
  {steps:length,winner_correct:map(select(.evaluation.token==.target))|length,
   prior_correct:map(select(.evaluation.frozen_token==.target))|length,
   target_rank_improved:map(select(.evaluation.gold_rank<.evaluation.gold_prior_rank))|length,
   target_rank_worsened:map(select(.evaluation.gold_rank>.evaluation.gold_prior_rank))|length,
   same_slot_stronger_rival:map(select(.evaluation.gold_rank>1 and
        .evaluation.gold_addresses==.evaluation.rival_addresses))|length};
def full($v): all($v[];.evaluation.token==.target);
require(length==670 and ([.[].step]==[range(670)]) and (map(.turn_id)|unique|length)==36;
        "need all 670 fit targets in physical order")
| require(all(.[]; . as $r | .evaluation as $e |
   ($r.target|type)=="number" and ($e.token|type)=="number" and ($e.frozen_token|type)=="number"
   and ($e.gold_rank>=1 and $e.gold_rank<=4095) and ($e.gold_prior_rank>=1 and $e.gold_prior_rank<=4095)
   and ($e.gold_addresses|type)=="array" and ($e.gold_addresses|length)==4 and ($e.rival_addresses|length)==4);
   "missing physical rank or slots")
| group_by(.turn)|map(sort_by(.step)) as $turns
| require(all($turns[]; . as $t|last.target==1 and (map(select(.target==1))|length)==1 and
        all(range(0;length); . as $i|$t[$i].prefix_len==$t[0].prefix_len+$i));
        "wrong causal fit reference order")
| {all:($turns|add|counts),opening:($turns|map(.[0])|counts),
    eos:($turns|map(last)|counts),whole_teacher_forced_turns:([$turns[]|select(full(.))]|length)}
