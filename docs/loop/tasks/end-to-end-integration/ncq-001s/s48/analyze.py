#!/usr/bin/env python3
"""S48 independently recomputed original-loss, credit-path and all-candidate causal receipt audit.
Does not rerun native executable, optimize weights, or open S21 TEST."""
import argparse,collections,hashlib,json
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
MODES=("read_only","copy_only","combined")
LABELS=("correct","exchanged")
DIRECTIONS=("descent","reverse")
CHECKPOINTS=(0,8,32,128)
CAUSAL_ARMS=("zero","read_only_correct_descent","copy_only_correct_descent","combined_correct_descent")
ORDINARY=(
"The river flowed beneath the ancient bridge",
"Soft rain settled across the distant valley",
"Quiet footsteps echoed along the empty corridor",
"Bright stars appeared above the mountain ridge")
ARMS=tuple(f"{m}_{label}_{di}" for m in MODES for label in LABELS for di in DIRECTIONS)
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def sign(n):return (n>0)-(n<0)
def replay_measures(rr):
    assert len(rr)==16 and {x["row_id"] for x in rr}==set(range(16))
    groups=collections.defaultdict(list)
    for x in rr:
        assert x["source_key_lag"]
        assert x["source_key_lag"] is True
        assert 0<=x["row_id"]<16
        context=x["row"]
        groups[(context["article"],context["reverse"],context["swap"])].append(x)
        assert x["gold_in_head0_top8"] in (True,False)
        assert x["gold_positive_head0_sparsemax"] in (True,False)
        assert not x["gold_positive_head0_sparsemax"] or x["gold_in_head0_top8"]
    assert len(groups)==8 and all(len(x)==2 for x in groups.values())
    return {
        "source_gold_rank1":sum(x["full_first_head_gold_rank"]==1 for x in rr),
        "source_gold_top8":sum(x["gold_in_head0_top8"] for x in rr),
        "source_gold_positive":sum(x["gold_positive_head0_sparsemax"] for x in rr),
        "greedy_correct":sum(x["next_token_correct"] for x in rr),
        "source_score_margin_sum":sum(x["gold_minus_rival"] for x in rr),
        "reciprocal_rank1_article1":sum(
            all(x["full_first_head_gold_rank"]==1 for x in group)
            for (article,_,_),group in groups.items() if article==1),
        "reciprocal_positive_article1":sum(
            all(x["gold_positive_head0_sparsemax"] for x in group)
            for (article,_,_),group in groups.items() if article==1),
        "reciprocal_greedy_article1":sum(
            all(x["next_token_correct"] for x in group)
            for (article,_,_),group in groups.items() if article==1),
    }
def run():
    pa=argparse.ArgumentParser()
    for name in ("receipt","checkpoint","tokenizer","summary"):pa.add_argument(name)
    a=pa.parse_args()
    rows=[json.loads(s) for s in Path(a.receipt).read_text().splitlines() if s.strip()]
    assert rows and rows[0]["stage"]=="input_seal"
    h=rows[0]
    assert h["schema"]=="ncq001s48/credit-causal-source/1"
    assert sha(a.checkpoint)==h["frozen_model_sha256"]==M
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==T
    assert not h["original_s21_test_opened"]
    assert not h["source_annotation_training"] and not h["source_oracle_used"]
    assert h["original_native_serving_unchanged"] and not h["model_checkpoint_written"]
    assert tuple(h["credit_modes"])==MODES
    assert tuple(h["labels"])==LABELS
    assert tuple(h["directions"])==DIRECTIONS
    assert h["optimizer_steps"]==128 and tuple(h["checkpoints"])==CHECKPOINTS
    assert (h["optimizer_lr_q8"],h["optimizer_wd_shift"],
        h["optimizer_eps"],h["optimizer_seed"])==(512,20,16,48)
    assert h["exposed_prompts"]==16 and h["train_prompts"]==2
    assert h["causal_fixed_score_budget"]==131072 and h["causal_key_cap"]==1<<25
    assert tuple(h["causal_probe_arms"])==CAUSAL_ARMS
    assert h["causal_probe_rows"]==[0,1]
    assert tuple(h["ordinary_text_controls"])==ORDINARY
    assert all(h[k]>0 for k in ("baseline_train_loss","baseline_article1_loss","baseline_ordinary_loss"))
    counts=collections.Counter(x["stage"] for x in rows)
    for label,num in {
        "input_seal":1,"original_gradient":1,"surrogate_gradient":6,
        "checkpoint":13*4,"train_source":13*4*2,
        "replay":14*16, # frozen baseline + zero and twelve final arms
        "causal_coverage":4*2,"integrity_gate":1,"learning_gate":1
    }.items():assert counts[label]==num,(label,counts[label],num)
    native=[x for x in rows if x["stage"]=="original_gradient"][0]
    assert native["nonzero_WQWK"]>=0 and len(native["native_gradient_sha256"])==64
    assert native["original_loss"]==h["baseline_train_loss"]
    gradients={x["arm"]:x for x in rows if x["stage"]=="surrogate_gradient"}
    assert set(gradients)=={f"{m}_{l}" for m in MODES for l in LABELS}
    for m in MODES:
        for l in LABELS:
            g=gradients[f"{m}_{l}"]
            assert g["mode"]==m and g["label"]==l
            assert g["train_target_loss"]>0 and g["wq_wk_nonzero"]>0
            assert len(g["wq_wk_hash"])==64
    rows_by_arm_step=collections.defaultdict(list)
    for x in rows:
        if x["stage"]=="train_source":rows_by_arm_step[(x["arm"],x["step"])].append(x)
    assert set(rows_by_arm_step)=={(arm,step) for arm in ("zero",)+ARMS for step in CHECKPOINTS}
    for (arm,step),two in rows_by_arm_step.items():
        assert len(two)==2 and {r["row"]["side"] for r in two}=={0,1}
        assert all(r["split"]=="train" for r in two)
        assert all(r["source_key_lag"] for r in two)
        assert all(r["source_annotation_evaluation_only"] for r in two)
        assert all((not r["gold_positive_head0_sparsemax"]) or r["gold_in_head0_top8"] for r in two)
    snapshots={(x["arm"],x["step"]):x for x in rows if x["stage"]=="checkpoint"}
    assert set(snapshots)=={(arm,step) for arm in ("zero",)+ARMS for step in CHECKPOINTS}
    for (arm,step),r in snapshots.items():
        assert r["correct_train_loss"]==r["coarse_train_loss"]+r["fine_train_loss"]
        assert len(r["geometry_sha256"])==64 and len(r["per_train_question"])==2
        assert sum(x["coarse_loss"] for x in r["per_train_question"])==r["coarse_train_loss"]
        assert sum(x["fine_loss"] for x in r["per_train_question"])==r["fine_train_loss"]
        assert sum(x["correct_loss"] for x in r["per_train_question"])==r["correct_train_loss"]
        for rec in r["per_train_question"]:
            assert rec["correct_loss"]==rec["coarse_loss"]+rec["fine_loss"]
            assert rec["exchanged_loss"]==rec["exchanged_coarse"]+rec["exchanged_fine"]
            assert rec["head0_positive"]==list(rec["head0_positive"])
            assert set(rec["head0_positive"]).issubset(set(rec["head0_selected"]))
            assert rec["visible"]>8
        if arm=="zero":
            assert r["changed_geometric_weights_vs_zero"]==0
            assert int(r["geometric_l1_vs_zero"])==0
        else:
            assert r["changed_geometric_weights_vs_zero"]>=0
            assert int(r["geometric_l1_vs_zero"])>=r["changed_geometric_weights_vs_zero"]
        if step==128:
            assert r["heldout_article1_correct_loss"]>0 and r["heldout_ordinary_text_loss"]>0
        else:
            assert r["heldout_article1_correct_loss"] is None
            assert r["heldout_ordinary_text_loss"] is None
    assert snapshots[("zero",0)]["correct_train_loss"]==h["baseline_train_loss"]
    replay_by=collections.defaultdict(list)
    for x in rows:
        if x["stage"]=="replay":replay_by[(x["arm"],x["step"])].append(x)
    assert set(replay_by)=={("frozen",0)}|{(arm,128) for arm in ("zero",)+ARMS}
    metrics={f"{arm}@{step}":replay_measures(z) for (arm,step),z in replay_by.items()}
    for arm in ARMS:
        assert snapshots[(arm,0)]["correct_train_loss"]==h["baseline_train_loss"]
    # Causal source perturbation integrity and analysis. Source roles only for read-only assessment.
    coverage={(x["arm"],x["row_id"]):x for x in rows if x["stage"]=="causal_coverage"}
    assert set(coverage)=={(arm,ri) for arm in CAUSAL_ARMS for ri in (0,1)}
    candidate=collections.defaultdict(list)
    scores=collections.defaultdict(lambda:collections.Counter())
    for x in rows:
        if x["stage"]!="causal_candidate":continue
        arm=x["arm"];ri=x["row_id"]
        assert (arm,ri) in coverage
        assert ri in (0,1) and x["original_s21_test_opened"] is False
        assert x["role_evaluation_only"] in ("gold","rival","other")
        assert x["fixed_score_budget"]==131072
        assert 1<=x["key_delta"]<=1<<25
        assert 0<=x["query_max_dimension"]<64
        assert x["query_max_sign"] in (-1,1)
        assert x["score_plus"]>=x["score_minus"]
        assert int(x["original_loss_difference"])==x["plus_native_loss"]-x["minus_native_loss"]
        assert x["plus_native_loss"]==x["plus_coarse_loss"]+x["plus_fine_loss"]
        assert x["minus_native_loss"]==x["minus_coarse_loss"]+x["minus_fine_loss"]
        assert x["baseline_native_loss"] in [q["correct_loss"] for q in snapshots[(arm,128)]["per_train_question"]]
        assert not x["plus_positive"] or x["plus_selected"]
        assert not x["minus_positive"] or x["minus_selected"]
        key=(arm,ri);candidate[key].append(x)
        m=scores[(arm,x["role_evaluation_only"])]
        m["cases"]+=1
        m["causal_loss_nonflat"]+=int(x["plus_native_loss"]!=x["minus_native_loss"])
        m["loss_plus_lower_than_original"]+=int(x["plus_native_loss"]<x["baseline_native_loss"])
        m["loss_minus_lower_than_original"]+=int(x["minus_native_loss"]<x["baseline_native_loss"])
        m["positive_support_from_increase"]+=int(x["plus_positive"] and not x["original_positive"])
        m["original_gold_positive_if_applicable"]+=int(x["original_positive"])
        m["loss_delta_sum"]+=int(x["original_loss_difference"])
        m["native_plus_loss_sum"]+=x["plus_native_loss"]
        m["native_minus_loss_sum"]+=x["minus_native_loss"]
    assert set(candidate)==set(coverage)
    assert counts["causal_candidate"]==sum(len(z) for z in candidate.values())
    for key,c in candidate.items():
        r=coverage[key]
        assert r["native_loss_parity"] is True
        assert r["visible"]==len(c)
        assert len({x["entry"] for x in c})==len(c)
        assert r["role_gold"]==r["role_rival"]==1
        assert r["role_other"]==len(c)-2
        assert sum(x["role_evaluation_only"]=="gold" for x in c)==1
        assert sum(x["role_evaluation_only"]=="rival" for x in c)==1
        assert all(x["key_delta"]==r["key_delta"] for x in c)
        assert all(x["query_max_dimension"]==r["query_max_coordinate"] for x in c)
        assert len(r["base_selected"])==8
        assert all(x["original_selected"]==(x["entry"] in r["base_selected"]) for x in c)
        assert all(x["original_positive"]==(x["entry"] in r["base_positive"]) for x in c)
    gate=[x for x in rows if x["stage"]=="integrity_gate"][0]
    assert gate["completed_surrogate_gradient_modes"]==6
    assert gate["completed_native_optimizer_arms"]==13
    assert gate["optimizer_steps_per_arm"]==128
    assert tuple(gate["checkpoint_steps"])==CHECKPOINTS
    assert gate["causal_probe_model_states"]==4 and gate["causal_probe_training_prefixes"]==2
    assert gate["exact_original_ntp_parity_required"] and not gate["original_s21_test_opened"]
    assert not gate["source_address_training"]
    assert gate["arms_with_train_loss_below_zero"]==sum(
        snapshots[(arm,128)]["correct_train_loss"]<snapshots[("zero",128)]["correct_train_loss"]
        for arm in ARMS)
    learn=[x for x in rows if x["stage"]=="learning_gate"][0]
    assert learn["evaluated_independently_from_fixed_controls"]
    assert not learn["promoted_checkpoint"] and not learn["original_s21_test_opened"]
    zero=snapshots[("zero",128)]
    comparisons={}
    qualified=[]
    for mode in MODES:
        descent=f"{mode}_correct_descent"
        reversal=f"{mode}_correct_reverse"
        desc=snapshots[(descent,128)]
        rev=snapshots[(reversal,128)]
        train_pass=(desc["correct_train_loss"]<zero["correct_train_loss"] and
            desc["correct_train_loss"]<rev["correct_train_loss"])
        held_pass=(desc["heldout_article1_correct_loss"]<=zero["heldout_article1_correct_loss"]
            and desc["heldout_ordinary_text_loss"]<=zero["heldout_ordinary_text_loss"])
        prev=metrics["zero@128"];cur=metrics[f"{descent}@128"];reverse=metrics[f"{reversal}@128"]
        source_pass=(
            (cur["reciprocal_positive_article1"]>prev["reciprocal_positive_article1"]
              and cur["reciprocal_positive_article1"]>reverse["reciprocal_positive_article1"])
            or
            (cur["reciprocal_rank1_article1"]>prev["reciprocal_rank1_article1"]
              and cur["reciprocal_rank1_article1"]>reverse["reciprocal_rank1_article1"]))
        if train_pass and held_pass and source_pass:qualified.append(mode)
        comparisons[mode]={
            "train_loss_gate":train_pass,
            "heldout_nondegradation_gate":held_pass,
            "reciprocal_source_gate":source_pass,
            "full_learning_qualification":train_pass and held_pass and source_pass,
            "correct_descent_minus_zero_train_loss":desc["correct_train_loss"]-zero["correct_train_loss"],
            "correct_descent_minus_reverse_train_loss":desc["correct_train_loss"]-rev["correct_train_loss"],
            "correct_descent_minus_zero_coarse_loss":desc["coarse_train_loss"]-zero["coarse_train_loss"],
            "correct_descent_minus_zero_fine_loss":desc["fine_train_loss"]-zero["fine_train_loss"],
            "correct_descent_minus_zero_article1_loss":desc["heldout_article1_correct_loss"]-zero["heldout_article1_correct_loss"],
            "correct_descent_minus_zero_ordinary_loss":desc["heldout_ordinary_text_loss"]-zero["heldout_ordinary_text_loss"],
        }
    out={
        "schema":"ncq001s48/independent-audit/1",
        "receipt_sha256":sha(a.receipt),"receipt_rows":len(rows),
        "stages":dict(counts),"frozen_checkpoint_and_tokenizer_sha256_verified":True,
        "sealed_s21_test_unopened":True,"source_address_supervised_training":False,
        "original_native_forward_modified":False,
        "all_13_original_adamw_128_step_trajectories_covered":True,
        "all_native_coarse_fine_loss_decomposition_parities_verified":True,
        "all_8_causal_visible_entry_coverages_verified":True,
        "native_WQWK_gradient_nonzero":native["nonzero_WQWK"],
        "surrogate_target_gradient_hashes":{
            m:{l:gradients[f"{m}_{l}"]["wq_wk_hash"] for l in LABELS} for m in MODES},
        "causal_by_arm_role":{str(k):dict(v) for k,v in scores.items()},
        "causal_candidate_total":counts["causal_candidate"],
        "checkpoint_final":{
            arm:{k:snapshots[(arm,128)][k] for k in (
                "correct_train_loss","coarse_train_loss","fine_train_loss",
                "heldout_article1_correct_loss","heldout_ordinary_text_loss",
                "changed_geometric_weights_vs_zero","geometric_l1_vs_zero")}
            for arm in ("zero",)+ARMS},
        "source_replay_metrics":metrics,
        "credit_mode_qualification":comparisons,
        "qualified_learning_modes":qualified,
        "new_model_checkpoint_promoted":False,
        "independently_rederived_full_native_backward":False,
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in (
        "source_replay_metrics","causal_by_arm_role","checkpoint_final")},indent=2,sort_keys=True))
if __name__=="__main__":run()
