#!/usr/bin/env python3
"""AR024c independent saved-only original Q15 score and training evidence audit.
Does not independently implement the original Butterfly forward/BPTT or AdamW.
"""
import json,sys,hashlib,collections
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
N="11629229ca4e92d427fdbb270042f3652f2cf2455dd0e780eceb7bd72d2c08b2"
P="0070076fde3b0b9fdd3fe0cd03352ae91639bfa535fe4cd1c41d397046d47cd4"
ARMS=["zero","original","read_only","copy_only","combined"]
TRAIN=[0,2,3];STRICT=[1,4,5]
ACTORS=["Adela","Annika","Aurelia","Cordelia","Callahan","Fintan","Avalon","Halcyon","Bastian","Cillian","Celina","Evelina","Delphine","Emmeline"]
VALUES=["arrow","balloon","barrel","baseball","beach","bicycle","bookshelf","branch","bridge","bucket","cabinet","castle","chair","cloth"]
def sha(blob):return hashlib.sha256(blob).hexdigest()
def key(x):return x["article"],x["reverse"],x["swap"],x["side"]
def pairkey(x):return x["article"],x["reverse"],x["swap"]
def score(q,k):
    assert len(q)==len(k)==64
    return max(-(1<<31),min((1<<31)-1,(sum(a*b for a,b in zip(q,k))+(1<<17))>>18))
def fixture(article,reverse,swap,side):
    parts=[f"{ACTORS[2*article+i]} carried the {VALUES[2*article+(i^int(swap))]}." for i in (0,1)]
    if reverse:parts.reverse()
    return f"{parts[0]} {parts[1]} What did {ACTORS[2*article+side]} carry?"
def main():
    native=Path(sys.argv[1]).read_bytes();historical=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes();tokenizer=Path(sys.argv[4]).read_bytes()
    output=Path(sys.argv[5])
    assert sha(native)==N and sha(historical)==P and sha(model)==M and sha(tokenizer)==T
    data=[json.loads(s) for s in native.splitlines()];prev=[json.loads(s) for s in historical.splitlines()]
    stages=collections.Counter(r["stage"] for r in data)
    assert stages=={"seal":1,"train_gradient":96,"gradient_seal":4,"trained_model":5,
                   "training_complete_seal":1,"readout":120,"pair":60,
                   "ordinary":20,"arm_summary":5,"summary":1}
    header=data[0]
    assert header["schema"]=="ar024c/original-native-offsupport-credit/1"
    assert header["frozen_model_sha256"]==M and header["tokenizer_sha256"]==T
    assert header["train_articles"]==TRAIN and header["heldout_articles"]==STRICT
    assert (header["train_cases"],header["heldout_cases"],header["heldout_reciprocal_pairs"])==(24,24,12)
    assert header["arms"]==ARMS and header["steps"]==64
    assert (header["gradient_divisor"],header["lr_q8"],header["wd_shift"],header["eps"],header["seed"])==(12,512,20,16,24025)
    assert header["sparse_skip"] and header["learn_pkm_keys"]
    assert header["original_forward_unchanged"] and header["S21_TEST_unopened"] and header["no_source_address_training"] and header["checkpoint_never_promoted"]
    prev_train={key(x):x for x in prev if x["stage"]=="train_gradient"}
    prev_eval={key(x):x for x in prev if x["stage"]=="readout" and x["arm"]=="zero"}
    assert len(prev_train)==len(prev_eval)==24
    train=[x for x in data if x["stage"]=="train_gradient"]
    assert len(train)==96
    expected_train={(article,rev,swap,side) for article in TRAIN for rev in (False,True) for swap in (False,True) for side in (0,1)}
    prev_original_zeros={key(x) for x in prev_train.values() if not any(v!=0 for v in x["source_vector"])}
    assert len(prev_original_zeros)==12
    seals={x["arm"]:x for x in data if x["stage"]=="gradient_seal"}
    assert set(seals)==set(ARMS[1:])
    observed_counts={}
    for arm in ARMS[1:]:
        rr=[x for x in train if x["arm"]==arm]
        assert len(rr)==24 and {key(x) for x in rr}==expected_train
        for x in rr:
            old=prev_train[key(x)]
            assert (x["target"],x["loss"])==(old["source_BPE"],old["original_masked_NTP"])
            assert x["true_original_masked_next_BPE_loss"] is True
            assert len(x["source_grad_sha256"])==64
            assert x["source_grad_nonzero"]==(x["source_grad_nonzero_count"]>0)
            e=x["prediction_evidence"]
            if arm=="original":
                assert x["source_grad_sha256"]==old["source_vector_sha256"]
                assert e["research_surrogate"] is False
            else:
                assert e["research_surrogate"] is True
                assert e["visible"]>=e["off_support"]>=0
                assert e["centered_nonzero"]>=0 and e["copy_nonzero"]>=0 and e["read_nonzero"]>=0
        count=sum(x["source_grad_nonzero"] for x in rr)
        rescued=sum(x["source_grad_nonzero"] and key(x) in prev_original_zeros for x in rr)
        seal=seals[arm]
        assert seal["total_train_NTP"]==sum(x["loss"] for x in rr)==49505138
        assert seal["examples_with_source_gradient"]==count
        assert seal["previously_zero_grad_examples_restored"]==rescued
        assert seal["source_gradient_nonzero_only"] is True
        assert 0<=seal["source_gradient_normalized_nz"]<=22528
        assert len(seal["source_gradient_normalized_sha256"])==64
        observed_counts[arm]={"nonzero_examples":count,"rescued_original_zeros":rescued,
            "surrogate_visible_candidates":sum(x["prediction_evidence"]["visible"] for x in rr),
            "surrogate_off_support":sum(x["prediction_evidence"]["off_support"] for x in rr),
            "surrogate_centered_credit":sum(x["prediction_evidence"]["centered_nonzero"] for x in rr)}
    assert observed_counts["original"]["nonzero_examples"]==12
    assert all(observed_counts[a]["rescued_original_zeros"]==12 and observed_counts[a]["nonzero_examples"]==24 for a in ARMS[2:])
    trained=[x for x in data if x["stage"]=="trained_model"]
    assert len(trained)==5 and [x["arm"] for x in trained]==ARMS
    assert all(x["steps"]==64 and x["original_model_sha256"]==M and x["no_checkpoint_saved"] for x in trained)
    assert all(len(x["trained_model_sha256"])==len(x["wqwk_parameter_sha256"])==64 for x in trained)
    seal=next(x for x in data if x["stage"]=="training_complete_seal")
    assert seal["arms"]==ARMS and seal["no_heldout_gradient"] and seal["trained_before_strict_evaluation"]
    assert seal["hashes"]==[{"arm":x["arm"],"sha256":x["trained_model_sha256"]} for x in trained]
    assert data.index(seal)<min(i for i,x in enumerate(data) if x["stage"]=="readout")
    readouts=[x for x in data if x["stage"]=="readout"]
    assert len(readouts)==120
    by_read={}
    for x in readouts:
        assert x["arm"] in ARMS and x["article"] in STRICT
        k=(x["arm"],key(x))
        assert k not in by_read
        old=prev_eval[key(x)]
        assert x["source_text"]==fixture(*key(x))
        assert x["prefix_sha256"]==old["prefix_sha256"]
        assert (x["physical_actor0_step"],x["physical_actor1_step"])==(old["physical_actor0_step"],old["physical_actor1_step"])
        assert x["original_next_BPE_target"]==old["original_next_BPE_target"]
        assert x["correct"]==(x["actual_original_greedy"]==x["original_next_BPE_target"])
        assert x["original_native_masked_next_BPE_loss"]==x["coarse_loss"]+x["fine_loss"]
        assert x["native_prepared_reference_parity_exact"] and x["physical_writer_lag_exact"] and x["true_masked_NTP_equals_probe"]
        q=x["q64"];k0=x["physical_actor0_k64"];k1=x["physical_actor1_k64"]
        assert len(q)==len(k0)==len(k1)==64
        a=score(q,k0);b=score(q,k1)
        assert (x["physical_score_actor0"],x["physical_score_actor1"],x["physical_margin_actor0_minus_actor1"])==(a,b,a-b)
        by_read[k]=x
    assert len(by_read)==120
    pairs=[x for x in data if x["stage"]=="pair"]
    assert len(pairs)==60
    pair_by_arm=collections.defaultdict(list)
    seen=set()
    for x in pairs:
        arm=x["arm"];k=pairkey(x)
        assert arm in ARMS and (arm,k) not in seen
        seen.add((arm,k))
        left=by_read[(arm,k+(0,))];right=by_read[(arm,k+(1,))]
        assert left["physical_actor0_k64"]==right["physical_actor0_k64"]
        assert left["physical_actor1_k64"]==right["physical_actor1_k64"]
        assert x["physical_fixed_actor0_k64"]==left["physical_actor0_k64"]
        assert x["physical_fixed_actor1_k64"]==left["physical_actor1_k64"]
        assert x["physical_identity_same_under_query"]
        assert (x["actor0_query_margin"],x["actor1_query_margin"])==(left["physical_margin_actor0_minus_actor1"],right["physical_margin_actor0_minus_actor1"])
        physical=x["actor0_query_margin"]>0 and x["actor1_query_margin"]<0
        generated=left["correct"] and right["correct"]
        second=left["correct"] if x["reverse"] else right["correct"]
        assert x["source_reciprocal"]==physical and x["generated_reciprocal"]==generated
        assert x["second_presented_correct"]==second
        pair_by_arm[arm].append(x)
    assert all(len(pair_by_arm[a])==12 for a in ARMS)
    ordinary=[x for x in data if x["stage"]=="ordinary"]
    assert len(ordinary)==20
    metrics={}
    for arm in ARMS:
        rows=[x for x in readouts if x["arm"]==arm]
        assert len(rows)==24 and {key(x) for x in rows}=={key(x) for x in prev_eval.values()}
        ordrows=[x for x in ordinary if x["arm"]==arm]
        assert len(ordrows)==4 and {x["id"] for x in ordrows}==set(range(4))
        for x in ordrows:
            assert x["loss"]==x["coarse_loss"]+x["fine_loss"]
            assert x["correct"]==(x["greedy"]==x["target"])
        metrics[arm]={
            "arm":arm,
            "strict_correct":sum(x["correct"] for x in rows),
            "strict_loss":sum(x["original_native_masked_next_BPE_loss"] for x in rows),
            "physical_reciprocal":sum(x["source_reciprocal"] for x in pair_by_arm[arm]),
            "generated_reciprocal":sum(x["generated_reciprocal"] for x in pair_by_arm[arm]),
            "second_presented_correct":sum(x["second_presented_correct"] for x in pair_by_arm[arm]),
            "ordinary4_loss":sum(x["loss"] for x in ordrows),
            "ordinary4_correct":sum(x["correct"] for x in ordrows)}
    summaries=[x for x in data if x["stage"]=="arm_summary"]
    assert [x["arm"] for x in summaries]==ARMS
    for x in summaries:
        assert {k:v for k,v in x.items() if k!="stage"}=={k:v for k,v in metrics[x["arm"]].items() if k!="ordinary4_correct"}
    zero=metrics["zero"];candidate=metrics["combined"]
    all_gates={
        "source_gradient_restored_at_least_10_of_12":observed_counts["combined"]["rescued_original_zeros"]>=10,
        "physical_reciprocal_at_least_2":candidate["physical_reciprocal"]>=2,
        "real_second_presented_next_BPE_at_least_1":candidate["second_presented_correct"]>=1,
        "generated_reciprocal_at_least_1":candidate["generated_reciprocal"]>=1,
        "original_ordinary4_nondegradation":candidate["ordinary4_loss"]<=zero["ordinary4_loss"],
        "original_strict24_nondegradation":candidate["strict_loss"]<=zero["strict_loss"]}
    assert candidate["generated_reciprocal"]==candidate["physical_reciprocal"]==candidate["strict_correct"]==0
    final=data[-1]
    assert final["stage"]=="summary" and final["arms"]==ARMS and final["train_cases"]==24
    assert final["heldout_cases_per_arm"]==24 and final["steps_per_arm"]==64
    assert final["combined_behavior_gate_without_gradient_eligibility"]==all(v for k,v in all_gates.items() if k!="source_gradient_restored_at_least_10_of_12")
    assert (final["combined_source_reciprocal"],final["combined_generated_reciprocal"],final["combined_second_presented"])==(candidate["physical_reciprocal"],candidate["generated_reciprocal"],candidate["second_presented_correct"])
    assert (final["strict_zero_loss"],final["strict_combined_loss"])==(zero["strict_loss"],candidate["strict_loss"])
    assert (final["ordinary_zero_loss"],final["ordinary_combined_loss"])==(zero["ordinary4_loss"],candidate["ordinary4_loss"])
    assert final["original_frozen_checkpoint_unchanged"] and final["S21_TEST_unopened"] and final["no_model_promoted"]
    result={
      "schema":"ar024c/independent-original-native-saved-receipt-audit/1",
      "native_receipt_sha256":N,
      "historical_original_native_receipt_sha256":P,
      "frozen_model_sha256":M,"tokenizer_sha256":T,
      "original_source_historical_gradient_hashes_reverified":24,
      "surrogate_preserves_original_forward_masked_loss_all_72_cases":True,
      "all_three_surrogates_restore_gradient_on_all_12_starved_examples":True,
      "all_120_original_native_greedy_and_60_fixed_source_pair_elections_checked":True,
      "all_20_original_ordinary_loss_and_greedy_outputs_checked":True,
      "independent_original_BPTT_or_AdamW_reimplementation":False,
      "original_native_step_parity_asserted_by_runner":True,
      "all_five_models_sealed_before_heldout":True,
      "train_gradient_eligibility":observed_counts,
      "heldout_metrics":[metrics[a] for a in ARMS],
      "all_preregistered_combined_gates":all_gates,
      "combined_full_gate_passed":all(all_gates.values()),
      "S21_TEST_unopened":True,"model_promoted":False}
    output.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k not in ["train_gradient_eligibility"]},indent=2,sort_keys=True))
if __name__=="__main__":main()
