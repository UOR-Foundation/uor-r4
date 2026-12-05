#!/usr/bin/env python3
"""Independent saved-only AR027 native geometric source / original BPE research audit.

Rehashes every original source and independently reconstructs signed native Q15
KV scores, 32D angle optimization arithmetic, strict fixed-physical-key pair
scores and actual GREEDY BPEs. Does NOT independently implement original full
ButterflyV4 forward/backprop, which is asserted by the real native runner.
"""
import json,sys,hashlib,collections
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
RECEIPT="1d422081f76a76338ab35e863550eea92423ce02350fbe8da0ce91c4d17bce1f"
PRIOR="11629229ca4e92d427fdbb270042f3652f2cf2455dd0e780eceb7bd72d2c08b2"
ARMS=["baseline","identity","fixed_angles","global_original_BPE_control","conditioned_original_BPE_train","conditioned_wrong_BPE_control"]
TRAIN=[0,2,3];STRICT=[1,4,5]
def sha(x):return hashlib.sha256(x).hexdigest()
def score(q,k):
    assert len(q)==len(k)==64
    return max(-(1<<31),min((1<<31)-1,(sum(int(a)*int(b) for a,b in zip(q,k))+(1<<17))>>18))
def key(x):return (x["article"],x["reverse"],x["swap"],x["side"])
def pairkey(x):return (x["article"],x["reverse"],x["swap"])
def derivative_sign(d):return int(d>0)-int(d<0)
def clamp(x):return max(-8192,min(8192,x))
def main():
    native=Path(sys.argv[1]).read_bytes()
    history=Path(sys.argv[2]).read_bytes()
    checkpoint=Path(sys.argv[3]).read_bytes()
    tokenizer=Path(sys.argv[4]).read_bytes()
    output=Path(sys.argv[5])
    assert (sha(native),sha(history),sha(checkpoint),sha(tokenizer))==(RECEIPT,PRIOR,MODEL,TOKENIZER)
    data=[json.loads(line) for line in native.splitlines()]
    old=[json.loads(line) for line in history.splitlines()]
    counts=collections.Counter(x["stage"] for x in data)
    assert counts=={"seal":1,"identity_parity":1,"angular_finite_difference_probe":1,
        "train_original_BPE_gradient":144,"train_transport_step":6,
        "trained_before_strict":1,"readout":144,"strict_pair":72,
        "ordinary":24,"arm_summary":6,"summary":1},counts
    header=data[0]
    assert header["schema"]=="ar027b/native-causal-conditioned-relation-transport/1"
    assert header["original_checkpoint_sha256"]==MODEL and header["original_tokenizer_sha256"]==TOKENIZER
    assert header["train_articles"]==TRAIN and header["strict_articles"]==STRICT
    assert header["train_cases"]==24 and header["strict_cases_per_arm"]==24
    assert header["reciprocal_pairs_per_arm"]==12
    assert header["physical_source_addresses_used_only_for_posthoc_grading"] is True
    assert header["no_S21_TEST_access"] and header["no_artifact_promotion"] and header["reference_prepared_same_kv_forward"]
    ident=next(x for x in data if x["stage"]=="identity_parity")
    assert ident["cases"]==6 and ident["every_original_native_token_greedy_hidden_carry_physical_memory_equal"]
    prevtrain={(x["article"],x["reverse"],x["swap"],x["side"]):x for x in old if x["stage"]=="train_gradient" and x["arm"]=="original"}
    prevstrict={key(x):x for x in old if x["stage"]=="readout" and x["arm"]=="zero"}
    assert len(prevtrain)==len(prevstrict)==24
    expected_train={(a,rev,sw,side) for a in TRAIN for rev in (False,True) for sw in (False,True) for side in (0,1)}
    expected_strict={(a,rev,sw,side) for a in STRICT for rev in (False,True) for sw in (False,True) for side in (0,1)}
    assert set(prevtrain)==expected_train and set(prevstrict)==expected_strict
    train=[r for r in data if r["stage"]=="train_original_BPE_gradient"]
    assert len(train)==144
    found=set()
    for r in train:
       kk=(r["arm"],r["epoch"],key(r))
       assert kk not in found;found.add(kk)
       assert r["arm"] in ARMS[3:] and r["epoch"] in (0,1)
       assert key(r) in expected_train
       source=prevtrain[key(r)]
       gold=source["target"]
       other=prevtrain[(r["article"],r["reverse"],r["swap"],1-r["side"])]["target"]
       assert r["target"]==(other if r["intentionally_wrong_target_control"] else gold)
       assert r["intentionally_wrong_target_control"]==(r["arm"]=="conditioned_wrong_BPE_control")
       assert r["original_native_BPTT"] and r["original_true_masked_BPE_loss"]>0
       assert len(r["theta_grad_32"])==32
       assert r["theta_grad_nonzero_coordinates"]==sum(g!=0 for g in r["theta_grad_32"])
       assert len(r["conditioner_grad_32x2"])==32
       assert all(len(pair)==2 for pair in r["conditioner_grad_32x2"])
       assert r["conditioner_grad_nonzero_coordinates"]==sum(x!=0 for pair in r["conditioner_grad_32x2"] for x in pair)
       if r["arm"]=="global_original_BPE_control":
          assert r["conditioner_grad_nonzero_coordinates"]==0
       if r["arm"] in ("global_original_BPE_control","conditioned_original_BPE_train") and r["epoch"]==0:
          assert r["original_true_masked_BPE_loss"]==source["loss"]
    assert len(found)==144
    training_steps=[r for r in data if r["stage"]=="train_transport_step"]
    assert len(training_steps)==6
    trained_angles={}
    trained_local={}
    training_stats=[]
    for arm in ARMS[3:]:
        current=[0]*32
        current_local=[] if arm=="global_original_BPE_control" else [[0,0] for _ in range(32)]
        for epoch in (0,1):
            sub=[x for x in train if x["arm"]==arm and x["epoch"]==epoch]
            assert len(sub)==24
            assert {key(x) for x in sub}==expected_train
            summaries=[r for r in training_steps if r["arm"]==arm and r["epoch"]==epoch]
            assert len(summaries)==1
            saved=summaries[0]
            summed=[sum(x["theta_grad_32"][j] for x in sub) for j in range(32)]
            assert summed==saved["sum_gradient_32"]
            assert saved["angles_before"]==current
            summed_local=[[sum(x["conditioner_grad_32x2"][j][k] for x in sub) for k in range(2)] for j in range(32)]
            assert saved["conditioner_sum_gradient_32x2"]==summed_local
            assert saved["conditioner_before"]==current_local
            if current_local == []:
                after_local=[]
                local_changes=0
            else:
                after_local=[[clamp(current_local[j][k]-128*derivative_sign(summed_local[j][k])) for k in range(2)] for j in range(32)]
                local_changes=sum(a!=b for before,after in zip(current_local,after_local) for a,b in zip(before,after))
            assert saved["conditioner_after"]==after_local
            assert saved["conditioner_changed_weights"]==local_changes
            assert saved["conditioner_gradient_nonzero_examples"]==sum(x["conditioner_grad_nonzero_coordinates"]>0 for x in sub)
            after=[clamp(a-256*derivative_sign(g)) for a,g in zip(current,summed)]
            assert saved["angles_after"]==after
            changed=sum(a!=b for a,b in zip(current,after))
            assert saved["changed_angles"]==changed
            assert saved["gradient_nonzero_count"]==sum(x["theta_grad_nonzero_coordinates"] for x in sub)
            assert saved["cases_with_nonzero_angle_gradient"]==sum(x["theta_grad_nonzero_coordinates"]>0 for x in sub)
            assert saved["train_correct_or_wrong_original_BPE_loss"]==sum(x["original_true_masked_BPE_loss"] for x in sub)
            assert saved["no_gold_physical_source_address"] is True
            assert saved["rule"]=="signed original BPE BPTT angular surrogate SGD base256 conditioner128"
            training_stats.append({"arm":arm,"epoch":epoch,"sum_original_NTP":saved["train_correct_or_wrong_original_BPE_loss"],
               "nonzero_gradient_examples":saved["cases_with_nonzero_angle_gradient"],
               "changed_angles":changed,
               "conditioner_weights_changed":local_changes,
               "conditioner_gradient_examples":saved["conditioner_gradient_nonzero_examples"]})
            current=after
            current_local=after_local
        trained_angles[arm]=current
        trained_local[arm]=None if current_local==[] else current_local
    fixed=[512 if i%2==0 else -512 for i in range(32)]
    expected_angles={"baseline":[],"identity":[0]*32,"fixed_angles":fixed,**trained_angles}
    expected_local={a:None for a in ARMS}
    expected_local.update(trained_local)
    ready=next(x for x in data if x["stage"]=="trained_before_strict")
    assert ready["no_strict_labels_used_in_optimizer"] and ready["original_model_checkpoint_unchanged"]
    assert len(ready["arms"])==6
    for i,arm in enumerate(ARMS):
        assert ready["arms"][i]=={"arm":arm,"angles":expected_angles[arm],"conditioner":expected_local[arm]}
    finite=next(x for x in data if x["stage"]=="angular_finite_difference_probe")
    assert key(finite) in expected_train
    assert finite["actual_original_BPE_loss"]==prevtrain[key(finite)]["loss"]
    assert finite["straight_through_derivative_not_exact_discrete_jacobian"]
    assert len(finite["angle_checks"])==4
    finite_diff_signs=[]
    for j,test in enumerate(finite["angle_checks"]):
        assert test["angle_index"]==j
        plus=test["native_BPE_loss_plus_64"]
        minus=test["native_BPE_loss_minus_64"]
        empirical=derivative_sign(plus-minus)
        assert test["empirical_finite_difference_sign"]==empirical
        agreement=empirical==derivative_sign(test["actual_BPTT_surrogate_theta_grad"])
        assert test["surrogate_sign_agreement"]==agreement
        finite_diff_signs.append(agreement)
    readouts=[x for x in data if x["stage"]=="readout"]
    assert len(readouts)==144
    readby={}
    for r in readouts:
        arm=r["arm"]
        kk=(arm,key(r))
        assert arm in ARMS and kk not in readby and key(r) in expected_strict
        oldrow=prevstrict[key(r)]
        assert r["prefix_sha256"]==oldrow["prefix_sha256"]
        assert r["source_text"]==oldrow["source_text"]
        assert r["original_next_BPE_target"]==oldrow["original_next_BPE_target"]
        assert r["physical_actor0_step"]==oldrow["physical_actor0_step"]
        assert r["physical_actor1_step"]==oldrow["physical_actor1_step"]
        assert r["correct"]==(r["actual_original_greedy"]==r["original_next_BPE_target"])
        assert r["original_native_masked_next_BPE_loss"]==r["coarse_loss"]+r["fine_loss"]
        assert r["native_prepared_reference_parity_exact"] and r["physical_writer_lag_exact"]
        assert r["true_masked_NTP_equals_probe"]
        q=r["q64"];a=r["physical_actor0_k64"];b=r["physical_actor1_k64"]
        assert len(q)==len(a)==len(b)==64
        s0=score(q,a);s1=score(q,b)
        assert (r["physical_score_actor0"],r["physical_score_actor1"])==(s0,s1)
        assert r["physical_margin_actor0_minus_actor1"]==s0-s1
        readby[kk]=r
    assert len(readby)==144
    for k in expected_strict:
        baseline=readby["baseline",k]
        identity=readby["identity",k]
        for field in ("q64","physical_actor0_k64","physical_actor1_k64",
                      "actual_original_greedy","original_native_masked_next_BPE_loss"):
            assert baseline[field]==identity[field],(k,field)
    pairs=[x for x in data if x["stage"]=="strict_pair"]
    assert len(pairs)==72
    metrics={arm:{"physical_reciprocal":0,"actual_generated_reciprocal":0,
        "real_second_presented_BPE_correct":0,"strict_actual_correct_BPE":0,
        "strict24_original_true_next_BPE_loss":0,"positive_actor_margin_separation_pairs":0,
        "actor_margin_separation_sum":0} for arm in ARMS}
    seen=set()
    for p in pairs:
        arm=p["arm"];kk=(arm,pairkey(p))
        assert arm in ARMS and kk not in seen;seen.add(kk)
        k0=pairkey(p)+(0,);k1=pairkey(p)+(1,)
        r0=readby[arm,k0];r1=readby[arm,k1]
        assert r0["physical_actor0_k64"]==r1["physical_actor0_k64"]
        assert r0["physical_actor1_k64"]==r1["physical_actor1_k64"]
        assert p["original_same_physical_writer_K64_across_queries"] is True
        m0=r0["physical_margin_actor0_minus_actor1"]
        m1=r1["physical_margin_actor0_minus_actor1"]
        assert (p["actor0_query_margin"],p["actor1_query_margin"])==(m0,m1)
        expected_physical=m0>0 and m1<0
        expected_generated=r0["correct"] and r1["correct"]
        expected_second=r0["correct"] if p["reverse"] else r1["correct"]
        assert p["physical_source_reciprocal"]==expected_physical
        assert p["generated_actual_reciprocal"]==expected_generated
        assert p["second_presented_native_BPE_correct"]==expected_second
        assert (p["greedy_actor0"],p["greedy_actor1"])==(r0["actual_original_greedy"],r1["actual_original_greedy"])
        assert (p["correct_native_BPE_actor0"],p["correct_native_BPE_actor1"])==(r0["correct"],r1["correct"])
        obj=metrics[arm]
        obj["physical_reciprocal"]+=int(expected_physical)
        obj["actual_generated_reciprocal"]+=int(expected_generated)
        obj["real_second_presented_BPE_correct"]+=int(expected_second)
        obj["strict_actual_correct_BPE"]+=int(r0["correct"])+int(r1["correct"])
        obj["strict24_original_true_next_BPE_loss"]+=r0["original_native_masked_next_BPE_loss"]+r1["original_native_masked_next_BPE_loss"]
        obj["positive_actor_margin_separation_pairs"]+=int(m0>m1)
        obj["actor_margin_separation_sum"]+=m0-m1
    assert len(seen)==72
    ordinary=[x for x in data if x["stage"]=="ordinary"]
    assert len(ordinary)==24
    prior_ordinary={x["id"]:x["target"] for x in old if x["stage"]=="ordinary" and x["arm"]=="zero"}
    assert len(prior_ordinary)==4
    for arm in ARMS:
        samples=[x for x in ordinary if x["arm"]==arm]
        assert len(samples)==4 and {x["id"] for x in samples}==set(range(4))
        for s in samples:
            assert s["target"]==prior_ordinary[s["id"]]
            assert s["original_true_NTP"]==s["coarse_loss"]+s["fine_loss"]
            assert s["correct"]==(s["greedy"]==s["target"])
            assert s["reference_prepared_and_original_BPTT_agree"]
        metrics[arm]["ordinary4_original_NTP"]=sum(x["original_true_NTP"] for x in samples)
        metrics[arm]["ordinary4_actual_correct_BPE"]=sum(x["correct"] for x in samples)
    saved={x["arm"]:x for x in data if x["stage"]=="arm_summary"}
    assert set(saved)==set(ARMS)
    for arm in ARMS:
        r=saved[arm]
        assert r["no_checkpoint_saved"] is True
        assert r["angles"]==expected_angles[arm]
        assert r["conditioner"]==expected_local[arm]
        for field,v in metrics[arm].items():
            if field=="actor_margin_separation_sum":
                assert r[field]==str(v)
            else:
                assert r[field]==v,(arm,field,r[field],v)
    assert metrics["baseline"]==metrics["identity"]
    summary=data[-1]
    assert summary["stage"]=="summary"
    assert summary["actual_original_BPE_inference_was_executed"] is True
    assert summary["actual_original_masked_BPE_BPTT_trained_angles"] is True
    assert summary["angular_gradient_is_piecewise_rounded_straight_through_surrogate"] is True
    assert summary["causal_QK_local_conditioner_trainable"] is True
    assert summary["original_frozen_checkpoint_unchanged"]
    assert summary["model_checkpoint_promoted"] is False and summary["S21_TEST_unopened"] is True
    original=metrics["baseline"];trained=metrics["conditioned_original_BPE_train"]
    qualified=(trained["physical_reciprocal"]>=2 and
      trained["actual_generated_reciprocal"]>=1 and
      trained["real_second_presented_BPE_correct"]>=1 and
      trained["ordinary4_original_NTP"]<=original["ordinary4_original_NTP"])
    assert summary["ar027_semantic_promotion_gate"]==qualified
    assert len(summary["arm_results"])==6
    for i,arm in enumerate(ARMS):
        assert summary["arm_results"][i]==saved[arm]
    report={
       "schema":"ar027b/independent-saved-native-causal-conditioned-transport-audit/1",
       "native_execution_receipt_sha256":RECEIPT,
       "historical_source_input_receipt_sha256":PRIOR,
       "checkpoint_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
       "original_natively_replayed_BPE_cases":144,
       "all_144_original_integer_QK_physical_scores_recomputed":True,
       "all_72_same-physical-key_actor-pair_elections_recomputed":True,
       "all_144_real_original_BPE_gradient_rows_checked":True,
       "all_6_original_BPE_base_and_conditioner_gradient_group_sums_and_signed_updates_recomputed":True,
       "all_24_original_ordinary_BPE_outputs_and_loss_sums_checked":True,
       "exact_original_noop_identity_agreement":True,
       "native_reference_prepared_parity_asserted_by_real_runner":True,
       "native_full_Butterfly_backprop_independently_implemented":False,
       "transport_angle_grad_is_a_straight_through_piecewise_surrogate":True,
       "finite_difference_sign_checks":finite_diff_signs,
       "training":training_stats,
       "measured_arms":[{"arm":a,**metrics[a],
          "angles":expected_angles[a],"conditioner":expected_local[a]} for a in ARMS],
       "trained_heldout_BPE_loss_improvement":original["strict24_original_true_next_BPE_loss"]-trained["strict24_original_true_next_BPE_loss"],
       "trained_ordinary4_NTP_change":trained["ordinary4_original_NTP"]-original["ordinary4_original_NTP"],
       "semantic_promotion_gate_passed":qualified,
       "original_checkpoint_untouched":True,
       "S21_TEST_unopened":True,"no_checkpoint_promoted":True,
    }
    output.write_text(json.dumps(report,sort_keys=True,indent=2)+"\n")
    print(json.dumps({k:v for k,v in report.items() if k not in ["measured_arms","training"]},indent=2,sort_keys=True))
if __name__=="__main__":main()
