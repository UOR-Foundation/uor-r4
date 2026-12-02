# jq -es -f audit-probe.jq NCQ_PROBE.jsonl WICK_PROBE.jsonl
# Every numerator is reconstructed from the 384 previously scored development observations.
def require(condition; msg): if condition then . else error(msg) end;
def countwhere(f): map(select(f))|length;
def same_geometry($a;$b):
  $a.margin==$b.margin and $a.rank==$b.rank and
  $a.own_mass==$b.own_mass and $a.partner_mass==$b.partner_mass;
def valid:
  . as $m | .native_interventions as $v | .baseline as $base
  | require(.side==0 or .side==1; "invalid side")
  | require(($v|length)==13 and (.fixed_boundary_reads|length)==5; "wrong intervention count")
  | require($v.noop_cue==$base and $v.noop_suffix==$base and $v.noop_keys==$base; "no-op mismatch")
  | require($v.within_passage_exchanged_keys.read.margin==(-$base.read.margin); "exchanged keys failed")
  | require(same_geometry(.fixed_boundary_reads.answer.value_predecessor;$base.read); "factored read mismatch")
  | require(([$base]+[$v[]])|all(.read.rank>=1 and (.read.picked|length)==8 and
      (.read.picked|unique|length)==8 and (.read.picked_scores|length)==8 and (.read.weights|length)==8
      and (.read.weights|add)>=32768 and (.read.weights|add)<(32768+(.read.weights|map(select(.>0))|length)) and .read.own_mass>=0 and .read.partner_mass>=0 and
      (.read.own_mass+.read.partner_mass)<=(.read.weights|add)); "invalid ranks or sparse mass");
def agg:
    . as $rows | {
      questions:length, correct:countwhere(.read.margin>0), exact_ties:countwhere(.read.margin==0),
      own_positive_mass:countwhere(.read.own_mass>0),
      rank1:countwhere(.read.rank==1),
      reciprocal_order_groups:(group_by([.article,.task,.load,.form,.swapped,.reversed])
        | map(require(length==2 and (map(.side)|sort)==[0,1];"missing paired question"))
        | countwhere(all(.read.margin>0))),
      fully_crossed_groups:(group_by([.article,.task,.load,.form])
        | map(require(length==8 and (map([.side,.swapped,.reversed])|unique|length)==8;"missing crossing"))
        | countwhere(all(.read.margin>0)))};
def native_summary($k):
  map(. as $r | (.native_interventions[$k] // .baseline) as $x
    | {article,task,load,form,reversed,swapped,side,read:$x.read,
       flip:((.baseline.read.margin>0)!=($x.read.margin>0)), first_changed:($x.first_id!=.baseline.first_id)})
  | (agg + {first_id_changed:countwhere(.first_changed), strict_sign_class_changed:countwhere(.flip)});
def factored_summary($q;$k):
  map({article,task,load,form,reversed,swapped,side,read:.fixed_boundary_reads[$q][$k]})|agg;
def totals:
  . as $r
  | {cells:length, native:([(["baseline"]+($r[0].native_interventions|keys))[] as $k
         | {key:$k,value:($r|native_summary($k))}]|from_entries),
     projected_read:([($r[0].fixed_boundary_reads|keys[]) as $q
       | ($r[0].fixed_boundary_reads[$q]|keys[]) as $k
       | {key:($q+"/"+$k),value:($r|factored_summary($q;$k))}]|from_entries)};
require(length==384; "both 192-row model files required")
| group_by(.model_sha)
| require(map(.[0].model_sha)|sort==(["2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d",
     "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"]|sort); "input hashes mismatch")
| map(.[0].model_sha as $sha | map(.measurement|valid)
  | require(length==192 and (map(.id)|unique|length)==192; "wrong DEV row count or duplicate IDs")
  | group_by([.task,.form,.load]) as $groups
  | require(($groups|length)==8 and all($groups[]; length==24); "missing task/load/form")
  | {model_sha:$sha, overall:totals,
       strata:[$groups[] | {task:.[0].task,form:.[0].form,load:.[0].load} + totals]})
