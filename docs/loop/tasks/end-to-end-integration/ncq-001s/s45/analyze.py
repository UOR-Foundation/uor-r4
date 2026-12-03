#!/usr/bin/env python3
"""S45 independent read-only experiment-audit: never execute or retune the native model."""
import argparse,collections,hashlib,json
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
GROUPS=("wq_b_in","wq_diag","wk_b_in","wk_diag")
SEEDS=(45,46,47,48);AMPS=(1,8,64,512);GRADS=(4,64,256)
ORDINARY=(
 "The river flowed beneath the ancient bridge",
 "Soft rain settled across the distant valley",
 "Quiet footsteps echoed along the empty corridor",
 "Bright stars appeared above the mountain ridge",
)
def sha(x):return hashlib.sha256(Path(x).read_bytes()).hexdigest()
def run():
 p=argparse.ArgumentParser()
 for name in ("receipt","model","tokenizer","summary"):p.add_argument(name)
 a=p.parse_args()
 rows=[json.loads(s) for s in Path(a.receipt).read_text().splitlines() if s.strip()]
 assert rows and rows[0]["stage"]=="input_seal"
 h=rows[0]
 assert h["schema"]=="ncq001s45/reachable-geometry/1"
 assert sha(a.model)==h["model_sha256"]==M and sha(a.tokenizer)==h["tokenizer_sha256"]==T
 assert h["s21_sealed_test_opened"] is False
 assert h["source_oracle_training"] is False
 assert h["source_address_annotations_evaluation_only"] is True
 assert h["original_forward_unchanged"] is True
 assert tuple(h["groups"])==GROUPS and tuple(h["seeds"])==SEEDS
 assert tuple(h["amplitudes"])==AMPS and tuple(h["optimizer_grad_magnitudes"])==GRADS
 assert h["first_coordinates"]==64
 assert (h["original_optimizer_lr_q8"],h["original_optimizer_wd_shift"],
         h["original_optimizer_eps"],h["original_optimizer_seed"])==(512,20,16,45)
 assert tuple(h["ordinary_heldout_examples"])==ORDINARY
 assert all(h[k]>0 for k in ("frozen_correct_train_loss","frozen_article1_loss","frozen_ordinary_loss"))
 stages=collections.Counter(x["stage"] for x in rows)
 assert stages=={"input_seal":1,"gradient_baseline":4,"direct_pair":64,
    "train_support":64,"replay":128,"zero_optimizer":1,
    "optimizer_trial":96,"mechanism_gate":1,"learning_gate":1},stages
 grads={x["group"]:x for x in rows if x["stage"]=="gradient_baseline"}
 assert set(grads)==set(GROUPS)
 for g in GROUPS:
  assert grads[g]["native_ntp_nonzero"]>=0
  assert grads[g]["surrogate_nonzero"]>=0
  assert len(grads[g]["native_sha256"])==len(grads[g]["surrogate_sha256"])==64
 direct={(x["group"],x["seed"],x["amplitude"]):x
         for x in rows if x["stage"]=="direct_pair"}
 assert set(direct)=={(g,s,amp) for g in GROUPS for s in SEEDS for amp in AMPS}
 assert len(direct)==64
 nonflat_small=0;sign_matches=0
 direct_group=collections.defaultdict(lambda:collections.Counter())
 for (g,seed,amp),x in direct.items():
  assert x["group"]==g and x["seed"]==seed and x["amplitude"]==amp
  assert int(x["native_loss_difference"])==x["positive_loss"]-x["negative_loss"]
  assert x["positive_loss"]>0 and x["negative_loss"]>0
  assert x["article1_plus"]>0 and x["article1_minus"]>0
  assert x["ordinary_plus"] is not None if amp==512 else x["ordinary_plus"] is None
  assert x["ordinary_minus"] is not None if amp==512 else x["ordinary_minus"] is None
  for direction in ("positive","negative"):
   count=x[f"{direction}_changed"]
   l1=int(x[f"{direction}_l1"]);l2=int(x[f"{direction}_l2"])
   assert 0<=count<=64 and l1>=count and l2>=count
   assert 0<=x[f"{direction}_clamped"]<=64
  assert len(x["surrogate_dot"]) and len(x["native_dot"])
  df=int(x["native_loss_difference"])
  pred=int(x["surrogate_dot"])
  orig=int(x["native_dot"])
  if amp<=64 and df!=0:nonflat_small+=1
  if amp==512 and pred!=0 and df!=0 and (pred>0)==(df>0):sign_matches+=1
  m=direct_group[g]
  m["pairs"]+=1;m["nonflat"]+=int(df!=0)
  m["direct_moved_both"]+=int(x["positive_changed"]>0 and x["negative_changed"]>0)
  m["small_nonflat"]+=int(amp<=64 and df!=0)
  m["surrogate_directional_match_amp512"]+=int(amp==512 and pred!=0 and df!=0 and (pred>0)==(df>0))
  m["original_native_gradient_nonzero"]+=int(orig!=0)
 zero=[x for x in rows if x["stage"]=="zero_optimizer"][0]
 assert zero["correct_train_loss"]>0 and zero["article1_loss"]>0 and zero["ordinary_loss"]>0
 assert len(zero["geometry_hash"])==64
 opt={(x["group"],x["seed"],x["raw_gradient_magnitude"],x["direction"]):x
       for x in rows if x["stage"]=="optimizer_trial"}
 assert set(opt)=={(g,s,m,d) for g in GROUPS for s in SEEDS
                  for m in GRADS for d in (-1,1)}
 assert len(opt)==96
 opt_nonflat=opt_support=opt_moved=0
 opt_group=collections.defaultdict(lambda:collections.Counter())
 for (g,seed,mag,d),x in opt.items():
  assert (x["group"],x["seed"],x["raw_gradient_magnitude"],x["direction"])==(g,seed,mag,d)
  assert x["zero_correct_train_loss"]==zero["correct_train_loss"]
  assert x["loss_changed_vs_zero"]==(x["correct_train_loss"]!=zero["correct_train_loss"])
  assert x["correct_train_loss"]>0 and x["article1_loss"]>0
  assert len(x["geometry_hash"])==64
  assert 0<=x["changed_parameters_vs_zero"]<=64
  l1=int(x["parameter_l1_vs_zero"]);l2=int(x["parameter_l2_vs_zero"])
  assert l1>=x["changed_parameters_vs_zero"] and l2>=x["changed_parameters_vs_zero"]
  assert (x["changed_parameters_vs_zero"]==0)==(l1==0)
  assert x["train_source_support_changes"] in (0,1,2)
  opt_nonflat+=int(x["loss_changed_vs_zero"])
  opt_support+=int(x["train_source_support_changes"]>0)
  opt_moved+=int(x["changed_parameters_vs_zero"]>0)
  q=opt_group[g];q["trials"]+=1
  q["moved"]+=int(x["changed_parameters_vs_zero"]>0)
  q["nonflat"]+=int(x["loss_changed_vs_zero"])
  q["support_change"]+=int(x["train_source_support_changes"]>0)
  if mag==4:q["small_gradient_moved"]+=int(x["changed_parameters_vs_zero"]>0)
  if mag==64:q["medium_gradient_moved"]+=int(x["changed_parameters_vs_zero"]>0)
  if mag==256:q["large_gradient_moved"]+=int(x["changed_parameters_vs_zero"]>0)
 mechanism=[x for x in rows if x["stage"]=="mechanism_gate"][0]
 assert mechanism["optimizer_trials_with_true_loss_changes"]==opt_nonflat
 assert mechanism["optimizer_trials_with_source_support_changes"]==opt_support
 assert mechanism["direct_pairs_nonflat_amplitude_le_64"]==nonflat_small
 assert mechanism["surrogate_matching_amplitude512"]==sign_matches
 assert mechanism["optimizer_reachable_objective_or_support"]==(opt_nonflat>0 or opt_support>0)
 assert mechanism["small_direct_objective_reachable"]==(nonflat_small>=2)
 assert mechanism["pass"]==((opt_nonflat>0 or opt_support>0) and nonflat_small>=2)
 learning=[x for x in rows if x["stage"]=="learning_gate"][0]
 assert learning["performed"] is False and learning["pass"] is False
 supports=collections.defaultdict(list)
 for x in rows:
  if x["stage"]=="train_support":supports[x["arm"]].append(x)
 assert set(supports)=={f"{g}_{s}_{sign}" for g in GROUPS for s in SEEDS for sign in ("plus","minus")}
 assert all(len(v)==2 for v in supports.values())
 for records in supports.values():
  assert all(x["stage"]=="train_support" for x in records)
  assert all(x["source_key_lag"] for x in records)
  assert len({x["row"]["side"] for x in records})==2
 full=collections.defaultdict(list)
 for x in rows:
  if x["stage"]=="replay":full[x["arm"]].append(x)
 assert set(full)=={f"{g}_45_{sign}_512" for g in GROUPS for sign in ("plus","minus")}
 assert all(len(z)==16 for z in full.values())
 replay={}
 for arm,z in full.items():
  assert all(x["source_key_lag"] for x in z)
  assert len({(x["row"]["article"],x["row"]["reverse"],x["row"]["swap"],x["row"]["side"]) for x in z})==16
  replay[arm]={
    "rank1":sum(x["full_first_head_gold_rank"]==1 for x in z),
    "top8":sum(x["gold_in_head0_top8"] for x in z),
    "positive":sum(x["gold_positive_head0_sparsemax"] for x in z),
    "greedy_correct":sum(x["next_token_correct"] for x in z),
    "source_margin":sum(x["gold_minus_rival"] for x in z)
  }
 out={
  "schema":"ncq001s45/independent-audit/1","receipt_sha256":sha(a.receipt),
  "receipt_rows":len(rows),"stages":dict(stages),
  "frozen_model_and_tokenizer_hashes_verified":True,
  "no_training_source_oracle":True,"original_s21_test_unopened":True,
  "direct_groups":{k:dict(v) for k,v in direct_group.items()},
  "optimizer_groups":{k:dict(v) for k,v in opt_group.items()},
  "optimizer_trials_with_weights_changed_vs_control":opt_moved,
  "direct_nonflat_below_or_equal_64":nonflat_small,
  "original_training_gradient_nonzero_groups":sum(int(grads[g]["native_ntp_nonzero"]>0) for g in GROUPS),
  "mechanism_gate":mechanism,"learning_gate":learning,
  "registered_16_exposed_replay":replay,
  "independent_rederivation_of_native_full_backward":False,
  "independent_rederivation_of_all_parameter_deltas":False,
  "no_new_optimizer_claimed_as_qualified":True,
 }
 Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
 print(json.dumps(out,indent=2,sort_keys=True))
if __name__=="__main__":run()
