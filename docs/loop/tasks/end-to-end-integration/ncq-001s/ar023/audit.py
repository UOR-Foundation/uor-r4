#!/usr/bin/env python3
"""Saved-only audit of AR023 native original next-BPE results.
Not an independent native Butterfly BPTT or AdamW engine.
"""
import json,sys,hashlib,collections
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
RECEIPT="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
ARMS=["zero","frozen_joint","online_readout","online_joint","online_joint_ordinary"]
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
CALIBRATION=["A narrow trail curled through the cedar forest","The lantern flickered beside the window","Several birds crossed the morning sky","A wooden boat drifted near the shore"]
ORDINARY=[
"The river flowed beneath the ancient bridge","Soft rain settled across the distant valley",
"Quiet footsteps echoed along the empty corridor","Bright stars appeared above the mountain ridge",
"Evening shadows stretched across the quiet garden","A silver train passed through the station",
"Several clouds drifted beyond the ridge","The small orchard bloomed after winter",
"Warm sunlight reached the kitchen floor","An old notebook rested on the desk",
"The distant harbor welcomed the fishing boats","Fresh snow covered the narrow village road",
"A careful artist mixed colors beside the window","Beneath the bridge a clear stream flowed",
"A gentle breeze moved the tall grasses","Many travelers crossed the stone courtyard"]
def sha(b):return hashlib.sha256(b).hexdigest()
def key(x):return (x["panel"],x["article"],x["swap"],x["reverse"],x["side"])
def audit():
 inputb=Path(sys.argv[1]).read_bytes()
 mb=Path(sys.argv[2]).read_bytes()
 tb=Path(sys.argv[3]).read_bytes()
 native=Path(sys.argv[4]).read_bytes()
 dest=Path(sys.argv[5])
 assert sha(inputb)==RECEIPT and sha(mb)==MODEL and sha(tb)==TOK
 source=[json.loads(l) for l in inputb.splitlines()]
 source=[r for r in source if r["stage"]=="row"]
 assert len(source)==192
 train=[r for r in source if r["article"]<2]
 strict=[r for r in source if r["article"]>=2]
 assert len(train)==len(strict)==96
 assert len({key(r) for r in train})==len({key(r) for r in strict})==96
 source_by_key={key(r):r for r in strict}
 schedule=[{"article":a,"panel":p,"swap":s,"reverse":rev,"side":side}
     for p in PANELS for s in (False,True) for a in (0,1)
     for rev in (False,True) for side in (0,1)]
 assert len(schedule)==96 and {key(r) for r in train}=={key(r) for r in schedule}
 r=[json.loads(l) for l in native.splitlines()]
 counts=collections.Counter(x["stage"] for x in r)
 print("RECEIPT_STAGES",dict(counts))
 assert counts=={"seal":1,"frozen_gradient_seal":1,"train_step":60,
     "trained_model":5,"training_complete_seal":1,"strict":480,
     "panel":30,"ordinary":80,"ordinary_summary":10,"summary":1}
 seal=r[0]
 assert seal["stage"]=="seal" and seal["schema"]=="ar023/online-native-hierarchical-credit/1"
 assert seal["model_sha256"]==MODEL and seal["tokenizer_sha256"]==TOK and seal["original_input_sha256"]==RECEIPT
 assert seal["arms"]==ARMS and seal["steps"]==12 and seal["minibatch_train_size"]==8
 assert (seal["lr_q8"],seal["wd_shift"],seal["eps"],seal["seed"])==(512,20,16,23023)
 assert seal["train_rows"]==seal["strict_rows"]==96 and seal["train_schedule"]==schedule
 assert seal["ordinary_calibration"]==CALIBRATION and seal["ordinary_heldout16"]==ORDINARY
 assert seal["ordinary4_first_four_of_ordinary16"] is True
 assert not set(CALIBRATION)&set(ORDINARY)
 assert seal["original_masked_next_BPE_only"] and seal["S21_TEST_unopened"] and seal["no_gold_source_address"]
 assert seal["original_model_unchanged"] is True
 frozen_grad=r[1]
 assert frozen_grad["stage"]=="frozen_gradient_seal" and frozen_grad["distinct_minibatches"]==12
 assert len(frozen_grad["original_batch_ntp"])==len(frozen_grad["frozen_WQWK_gradient_sha256"])==12
 assert all(x>0 for x in frozen_grad["original_batch_ntp"])
 assert frozen_grad["actual_original_hierarchical_BPTT"] is True
 steps=[x for x in r if x["stage"]=="train_step"]
 assert len(steps)==60
 by_arm={arm:[x for x in steps if x["arm"]==arm] for arm in ARMS}
 assert all(len(v)==12 for v in by_arm.values())
 for arm,items in by_arm.items():
  assert [x["step"] for x in items]==list(range(1,13))
  for j,x in enumerate(items):
   assert x["panel"]==PANELS[j//2] and x["swap"]==(j%2==1)
   assert x["batch_size"]==8 and x["original_adamw_step"] is True
   assert x["original_native_gradient_recomputed"]==(arm not in ("zero","frozen_joint"))
   assert all(len(x[k])==64 for k in ("source_grad_sha256","coarse_grad_sha256","fine_grad_sha256","wqwk_parameter_sha256_after_update"))
   assert x["frozen_original_batch_source_sha256"]==frozen_grad["frozen_WQWK_gradient_sha256"][j]
   if arm=="zero":
    assert x["source_nonzero"]==x["coarse_nonzero"]==x["fine_nonzero"]==0 and x["train_loss_pre_update"]==0
   elif arm=="online_readout":
    assert x["source_nonzero"]==0 and x["coarse_nonzero"]>0 and x["fine_nonzero"]>0 and x["train_loss_pre_update"]>0
   else:
    assert x["source_nonzero"]>0 and x["coarse_nonzero"]>0 and x["fine_nonzero"]>0 and x["train_loss_pre_update"]>0
   if arm=="frozen_joint":assert x["source_grad_sha256"]==x["frozen_original_batch_source_sha256"]
   assert (x["ordinary_calibration_loss_pre_update"] is not None)==(arm=="online_joint_ordinary")
 changed={arm:sum(x["source_grad_sha256"]!=x["frozen_original_batch_source_sha256"] for x in xs) for arm,xs in by_arm.items()}
 assert changed["frozen_joint"]==0
 assert changed["online_joint"]>0 and changed["online_joint_ordinary"]>0
 trained=[x for x in r if x["stage"]=="trained_model"]
 assert [x["arm"] for x in trained]==ARMS
 for arm,x in zip(ARMS,trained):
  assert x["steps"]==12 and x["checkpoint_not_saved_or_promoted"] and x["heldout_not_used_for_optimizer"]
  assert x["wqwk_parameter_sha256"]==by_arm[arm][-1]["wqwk_parameter_sha256_after_update"]
  assert len(x["checkpoint_sha256"])==64
 complete=next(x for x in r if x["stage"]=="training_complete_seal")
 assert complete["all_trained_before_heldout"] and complete["arm_names"]==ARMS
 assert complete["final_model_hashes"]==[{"arm":x["arm"],"hash":x["checkpoint_sha256"]} for x in trained]
 assert r.index(complete)<min(i for i,x in enumerate(r) if x["stage"]=="strict")
 strict_rows=[x for x in r if x["stage"]=="strict"]
 assert len(strict_rows)==480
 panel_rows=[x for x in r if x["stage"]=="panel"]
 assert len(panel_rows)==30
 ordinary_rows=[x for x in r if x["stage"]=="ordinary"]
 assert len(ordinary_rows)==80
 ordinary_sums=[x for x in r if x["stage"]=="ordinary_summary"]
 assert len(ordinary_sums)==10
 counted=[];episodes_by_arm={}
 for arm in ARMS:
  rows=[x for x in strict_rows if x["arm"]==arm]
  assert len(rows)==96 and len({key(x) for x in rows})==96
  for x in rows:
   original_row=source_by_key[key(x)]
   assert x["target"]==original_row["target"]
   assert x["prefix_sha256"]==original_row["prefix_sha256"]
   assert x["correct"]==(x["greedy"]==x["target"])
   assert x["loss"]==x["coarse_loss"]+x["fine_loss"]
   assert x["loss"]>0
   assert x["original_native_forward_vs_prepared_exact"] is True
   assert x["physical_writer_key_lag_exact"] is True
   assert x["original_masked_next_BPE_gradient_loss_parity"] is True
   assert type(x["gold_source_positive"])==bool
  for p in PANELS:
   v=[x for x in rows if x["panel"]==p]
   assert len(v)==16 and {x["article"] for x in v}=={2,3}
   episodes=collections.defaultdict(dict)
   for x in v:episodes[(x["article"],x["reverse"],x["swap"])][x["side"]]=x["correct"]
   assert len(episodes)==8 and all(set(q)=={0,1} for q in episodes.values())
   both={k for k,q in episodes.items() if q[0] and q[1]}
   episodes_by_arm[arm,p]=both
   rec={"stage":"panel","arm":arm,"panel":p,"n":len(v),
    "correct":sum(x["correct"] for x in v),
    "first_correct":sum(x["correct"] for x in v if x["side"]==int(x["reverse"])),
    "second_correct":sum(x["correct"] for x in v if x["side"]!=int(x["reverse"])),
    "reciprocal":len(both),"episodes":8,
    "loss":sum(x["loss"] for x in v),
    "gold_source_positive":sum(x["gold_source_positive"] for x in v)}
   assert rec in panel_rows
   counted.append(rec)
 ordinary_expected={}
 # Cross-check immutable original ordinary16 token IDs if provided.
 if len(sys.argv)>6:
  prior=[json.loads(l) for l in Path(sys.argv[6]).read_bytes().splitlines()]
  ordinary_expected={x["article"]:x["target"] for x in prior if x["stage"]=="row" and x["panel"]=="ordinary16"}
  assert len(ordinary_expected)==16
 ordinary_agg=[]
 for arm in ARMS:
  rs=[x for x in ordinary_rows if x["arm"]==arm]
  assert len(rs)==16 and {x["id"] for x in rs}==set(range(16))
  for x in rs:
   assert x["correct"]==(x["greedy"]==x["target"])
   assert x["loss"]==x["coarse_loss"]+x["fine_loss"]
   assert x["original_masked_next_BPE_gradient_loss_parity"] is True
   if ordinary_expected:assert x["target"]==ordinary_expected[x["id"]]
  for name,n in [("ordinary4",4),("ordinary16",16)]:
   sub=[x for x in rs if x["id"]<n]
   calc={"stage":"ordinary_summary","arm":arm,"panel":name,"n":n,
     "correct":sum(x["correct"] for x in sub),
     "loss":sum(x["loss"] for x in sub),
     "coarse_loss":sum(x["coarse_loss"] for x in sub),
     "fine_loss":sum(x["fine_loss"] for x in sub)}
   assert calc in ordinary_sums
   ordinary_agg.append(calc)
 def total(arm,field):
  return sum(x[field] for x in counted if x["arm"]==arm)
 def ordloss(arm,panel):
  return next(x["loss"] for x in ordinary_agg if x["arm"]==arm and x["panel"]==panel)
 qualifications=[]
 for arm in ("online_joint","online_joint_ordinary"):
  episodes={episode for panel in PANELS for episode in episodes_by_arm[arm,panel]}
  articles={k[0] for k in episodes}
  hard=["variable_clause","passive_voice","two_hop_container","repeated_actor_distractors"]
  gates={
    "arm":arm,
    "strict_correct_at_least_4":total(arm,"correct")>=4,
    "strict_above_online_readout_by_2":total(arm,"correct")>=total("online_readout","correct")+2,
    "strict_above_frozen_joint_by_2":total(arm,"correct")>=total("frozen_joint","correct")+2,
    "reciprocal_two_or_more":total(arm,"reciprocal")>=2,
    "reciprocal_both_heldout_articles":articles=={2,3},
    "strict_second_on_each_hard_panel":all(next(x for x in counted if x["arm"]==arm and x["panel"]==p)["second_correct"]>=1 for p in hard),
    "strict_NTP_nondegradation":total(arm,"loss")<=total("zero","loss"),
    "ordinary4_NTP_nondegradation":ordloss(arm,"ordinary4")<=ordloss("zero","ordinary4"),
    "ordinary16_NTP_nondegradation":ordloss(arm,"ordinary16")<=ordloss("zero","ordinary16"),
  }
  qualifications.append({"arm":arm,"basic_qualified":all(v for k,v in gates.items() if k!="arm"),"gates":gates})
 final=r[-1]
 assert final["stage"]=="summary" and final["arms"]==ARMS
 assert final["train_minibatches"]==12 and final["train_contexts"]==final["heldout_contexts_per_arm"]==96
 assert final["original_adamw_updates_per_arm"]==12
 assert final["native_ref_prepared_parity"] is True and final["native_research_probe_original_masked_NTP_parity"] is True
 assert final["original_checkpoint_sha256"]==MODEL and final["original_checkpoint_unchanged"] is True
 assert final["ordinary4_subset_of_ordinary16"] is True
 assert final["S21_TEST_unopened"] is True and final["no_checkpoint_promoted"] is True
 assert final["predeclared_qualification"]==qualifications
 measured=[{"arm":a,"strict_correct":total(a,"correct"),"reciprocal":total(a,"reciprocal"),
    "strict_original_NTP":total(a,"loss"),
    "ordinary4_original_NTP":ordloss(a,"ordinary4"),
    "ordinary16_original_NTP":ordloss(a,"ordinary16")} for a in ARMS]
 assert final["measured"]==measured
 # Crucial distinction: native-step seals prove recomputation by different
 # native gradient digests but do not independently implement BPTT/AdamW.
 result={"schema":"ar023/saved-only-native-online-gradient-audit/1",
   "original_model_sha256":MODEL,"tokenizer_sha256":TOK,
   "original_input_sha256":RECEIPT,"native_receipt_sha256":sha(native),
   "native_receipt_rows":len(r),"true_original_native_masked_NTP_loss_probe_asserted_for_each_strict_and_ordinary":True,
   "frozen_gradient_batches":12,"train_minibatches":12,"training_examples":96,
   "strict_examples_per_arm":96,"original_AdamW_steps_per_arm":12,
   "all_five_native_training_arms_verified_from_receipts":True,
   "original_gradient_recomputation_changed_from_frozen":changed,
   "original_training_order_frozen_and_exhaustive":True,
   "frozen_checkpoint_training_params_unchanged":True,
   "original_native_full_BPTT_independently_reimplemented":False,
   "original_native_AdamW_independently_reimplemented":False,
   "all_480_strict_outcomes_and_30_panel_aggregates_recomputed":True,
   "all_80_ordinary_outcomes_and_10_summaries_recomputed":True,
   "ordinary16_greedy_target_labels_crosschecked_original_receipt":bool(ordinary_expected),
   "ordinary4_overlaps_ordinary16":True,
   "measured":measured,"qualifications":qualifications,
   "any_qualified":any(x["basic_qualified"] for x in qualifications),
   "panel_results":counted,
   "no_original_model_promoted":True}
 dest.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
 print(json.dumps({k:v for k,v in result.items() if k!="panel_results"},indent=2,sort_keys=True))
if __name__=="__main__":audit()
