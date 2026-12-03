#!/usr/bin/env python3
"""Independent S53 original loss-derived gate/coarse gradient and native readout and prespecified gate audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","source_wqwk","gate_only","gate_plus_wqwk","coarse_only","coarse_plus_wqwk")
PANELS=("s25_exposed","novel_unseen_context")
ABLS=("gate_zero","slot_weights_zero","all_candidate_slots_removed")
ORDINARY=("The river flowed beneath the ancient bridge",
          "Soft rain settled across the distant valley",
          "Quiet footsteps echoed along the empty corridor",
          "Bright stars appeared above the mountain ridge")
CALIBRATION=("A narrow trail curled through the cedar forest",
"The lantern flickered beside the window",
"Several birds crossed the morning sky",
"A wooden boat drifted near the shore")
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def check_vote(x):
    assert x["exact_all_64_coarse_scores_parity"] is True
    assert x["exact_all_64_chosen_fine_scores_parity"] is True
    assert x["exact_original_coarse_fine_loss_parity"] is True
    assert x["original_fast_prep_greedy_parity"] is True
    assert x["source_position_evaluation_only"] is True
    assert x["source_key_lag"] is True
    assert x["native_full_loss"]==x["native_coarse_loss"]+x["native_fine_loss"]
    assert x["greedy_correct"]==(x["original_greedy"]==x["gold_id"])
    assert x["coarse_choice_matches_target"]==(x["chosen_coarse"]==x["target_coarse"])
    assert x["gold_source_positive"] is False or x["gold_source_top8"]
    assert x["gold_target_copy_slot_weight"]>=0 and x["rival_target_copy_slot_weight"]>=0
    assert x["source_target_head0_copy_vote_positive"]==(x["gold_target_copy_slot_weight"]>0)
    assert x["source_rival_head0_copy_vote_positive"]==(x["rival_target_copy_slot_weight"]>0)
    assert len(x["copy_head0_selected"])==len(x["copy_head0_q15_weights"])==8
    assert x["head0_gate"]==x["copy_gate_all"][0]
    assert x["head0_gate"]>0
    assert sum(x["copy_gate_all"])==x["all_gate_sum"]
    assert x["head0_gate_preclamp"]!=None
    assert x["copy_original_target_q48_mass"]>0 and x["zero_copy_target_q48_mass"]>0
    assert x["copy_slot_count"]==len(x["copy_slots_head0"])
    assert len(x["ablations"])==3
    by={y["kind"]:y for y in x["ablations"]}
    assert set(by)==set(ABLS)
    for kind,a in by.items():
        assert a["original_ntp_loss"]==a["original_coarse_loss"]+a["original_fine_loss"]
        assert a["loss_delta_from_original"]==a["original_ntp_loss"]-x["native_full_loss"]
        assert a["target_q48_mass"]>0
        if kind=="gate_zero":
            assert a["head0_gate"]==0 and a["gate_sum"]==0
            assert a["target_q48_mass"]==x["zero_copy_target_q48_mass"]
        else:
            assert a["head0_gate"]==x["head0_gate"]
            assert a["gate_sum"]==x["all_gate_sum"]
    assert by["slot_weights_zero"]["original_ntp_loss"]==by["all_candidate_slots_removed"]["original_ntp_loss"]
    assert by["slot_weights_zero"]["target_q48_mass"]==by["all_candidate_slots_removed"]["target_q48_mass"]
def recap(rows):
    v=collections.Counter()
    for x in rows:
        v["n"]+=1
        v["gold_rank1"]+=int(x["gold_source_rank1"])
        v["gold_positive"]+=int(x["gold_source_positive"])
        v["gold_top8"]+=int(x["gold_source_top8"])
        v["gold_copy_slot_positive"]+=int(x["gold_target_copy_slot_weight"]>0)
        v["gold_positive_but_wrong"]+=int(x["gold_source_positive"] and not x["greedy_correct"])
        v["gold_positive_but_coarse_wrong"]+=int(x["gold_source_positive"] and not x["coarse_choice_matches_target"])
        v["greedy_correct"]+=int(x["greedy_correct"])
        v["correct_coarse"]+=int(x["coarse_choice_matches_target"])
        v["gated_copy_nonzero"]+=int(x["head0_gate"]>0)
        v["original_ntp_loss"]+=x["native_full_loss"]
        for y in x["ablations"]:
            k=y["kind"]
            v[f"{k}_loss_difference_sum"]+=y["loss_delta_from_original"]
            v[f"{k}_loss_improves"]+=int(y["loss_delta_from_original"]<0)
            v[f"{k}_loss_degrades"]+=int(y["loss_delta_from_original"]>0)
            v[f"{k}_mass_changed"]+=int(y["target_q48_mass"]!=x["copy_original_target_q48_mass"])
    return dict(v)
def episodes(rows):
    groups=collections.defaultdict(list)
    for x in rows:
        c=x["source_context"]
        groups[(c["article"],c["reverse"],c["swap"])].append(x)
    assert all(len(g)==2 for g in groups.values()) and len(groups)==8
    return {
        "reciprocal_source_positive":sum(all(x["gold_source_positive"] for x in g) for g in groups.values()),
        "reciprocal_rank1":sum(all(x["gold_source_rank1"] for x in g) for g in groups.values()),
        "reciprocal_greedy":sum(all(x["greedy_correct"] for x in g) for g in groups.values()),
        "article1_reciprocal_greedy":sum(all(x["greedy_correct"] for x in g)
           for (article,_,_),g in groups.items() if article==1)
    }


def margin_audit(x):
    assert x["stage"]=="coarse_margin"
    context=x["source_context"]
    assert x["source_key_lag"]
    assert x["original_gold_copy_vote_positive"] in (True,False)
    assert x["original_gold_positive"] in (True,False)
    assert x["original_full_next_token_loss"]==x["original_coarse_loss"]+x["original_fine_loss"]
    assert x["target_coarse_cell"] in range(64)
    assert x["selected_coarse_cell"] in range(64)
    eligible=x["admissible_64"]
    assert len(eligible)==64 and eligible[x["target_coarse_cell"]]
    assert len(x["raw_all_64"])==len(x["original_mixed_all_64"])==len(x["copy_sum_all_64"])==64
    votes=x["all_copy_heads_coarse_64"]
    gates=x["all_copy_gates"]
    assert votes and len(votes)==len(gates)
    assert all(len(v)==64 for v in votes)
    assert all(v>=0 for v in gates)
    assert all(sum(v[c] for v in votes)==x["copy_sum_all_64"][c] for c in range(64))
    def best(values,drop_target=False):
        return max((i for i in range(64) if eligible[i] and (not drop_target or i!=x["target_coarse_cell"])),
            key=lambda c:(values[c],-c))
    assert best(x["original_mixed_all_64"])==x["selected_coarse_cell"]
    assert best(x["raw_all_64"],True)==x["raw_best_rival"]
    assert best(x["copy_sum_all_64"],True)==x["copy_best_rival"]
    assert best(x["original_mixed_all_64"],True)==x["mixed_best_rival"]
    tc=x["target_coarse_cell"]
    assert x["raw_target_minus_rival"]==x["raw_all_64"][tc]-x["raw_all_64"][x["raw_best_rival"]]
    assert x["copy_target_minus_rival"]==x["copy_sum_all_64"][tc]-x["copy_sum_all_64"][x["copy_best_rival"]]
    assert x["original_mixed_target_minus_rival"]==x["original_mixed_all_64"][tc]-x["original_mixed_all_64"][x["mixed_best_rival"]]
    assert x["copy_top1"]==(best(x["copy_sum_all_64"])==tc)
    assert x["copy_target_tied_with_other"]==any(eligible[i] and i!=tc and x["copy_sum_all_64"][i]==x["copy_sum_all_64"][tc] for i in range(64))
    def mix(original,per_head):
        acc=(32768-sum(gates))*int(original)
        acc+=sum(gates[i]*per_head[i] for i in range(len(gates)))
        return max(-(2**31),min(2**31-1,(acc+16384)>>15))
    for c in range(64):
        assert mix(x["raw_all_64"][c],[v[c] for v in votes])==x["original_mixed_all_64"][c]
    source=x["original_gold_positive"] and x["original_gold_copy_vote_positive"]
    cat=("source_not_transported" if not source
        else "copy_cell_not_top1" if not x["copy_top1"]
        else "copy_top1_raw_mixed_loses" if x["selected_coarse_cell"]!=tc
        else "correct_coarse_wrong_fine" if not x["original_greedy_correct"]
        else "correct_next_token")
    assert x["classification"]==cat,(cat,x["classification"])
    factors=x["whole_vote_factors"]
    expected=[(0,1),(1,2),(1,1),(2,1)]
    assert len(factors)==4
    for (num,den),f in zip(expected,factors):
        assert (f["factor_num"],f["factor_den"])==(num,den)
        assert f["factor"]==f"{num}/{den}"
        assert f["head0_gate_unchanged"] is True
        assert len(f["mixed_all_64"])==64
        # Reconstruct each source's original native per-head coarse scores after
        # whole-slot weight scaling, not a target-selected score adjustment.
        # Each coarse slot vote is a sum of originally nonnegative i32 votes;
        # uniform integer scale truncates every per-slot weight, NOT each coarse total.
        # At factor0 we can fully recompute from raw+gate, and at factor1 from original votes.
        if num==0:
            assert all(f["mixed_all_64"][c]==mix(x["raw_all_64"][c],[0]*len(gates))
                       for c in range(64))
        if num==1 and den==1:
            assert f["mixed_all_64"]==x["original_mixed_all_64"]
            assert f["original_native_coarse_loss"]==x["original_coarse_loss"]
        assert best(f["mixed_all_64"])==f["selected_coarse"]
        assert f["target_cell_wins"]==(best(f["mixed_all_64"])==tc)
        rival=best(f["mixed_all_64"],True)
        assert f["best_rival_coarse"]==rival
        assert f["target_cell_score"]==f["mixed_all_64"][tc]
        assert f["best_rival_score"]==f["mixed_all_64"][rival]
        assert f["target_margin"]==f["target_cell_score"]-f["best_rival_score"]
        assert f["coarse_loss_delta"]==f["original_native_coarse_loss"]-x["original_coarse_loss"]
    assert x["exact_factor1_original_all64_parity"] is True

def run():
    ap=argparse.ArgumentParser()
    for k in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(k)
    args=ap.parse_args()
    data=[json.loads(x) for x in Path(args.receipt).read_text().splitlines() if x.strip()]
    assert data and data[0]["stage"]=="input_seal"
    seal=data[0]
    assert seal["schema"]=="ncq001s53/original-gate-coarse-gradient/1"
    assert sha(args.checkpoint)==seal["model_sha256"]==M
    assert sha(args.tokenizer)==seal["tokenizer_sha256"]==T
    assert not seal["s21_test_opened"] and not seal["source_address_training"]
    assert seal["production_native_forward_unchanged"] and not seal["checkpoint_written"]
    assert tuple(seal["arms"])==ARMS and seal["native_steps"]==128
    assert (seal["optimizer_seed"],seal["lr_q8"],seal["wd_shift"],seal["eps"])==(53,512,20,16)
    assert (seal["source_train8"],seal["article1_heldout8"],seal["novel16"],seal["ordinary_heldout4"])==(8,8,16,4)
    assert tuple(seal["ordinary_heldout_texts"])==ORDINARY
    assert tuple(seal["ordinary_calibration_texts"])==CALIBRATION
    assert set(CALIBRATION).isdisjoint(ORDINARY)
    assert seal["source_target_training_only"] is True
    assert seal["all64_native_coarse_score_parity_required"]
    assert len(seal["novel_contexts"])==16
    assert [x["index"] for x in seal["novel_contexts"]]==list(range(16))
    assert len(set(x["sha256"] for x in seal["novel_contexts"]))==16
    counts=collections.Counter(x["stage"] for x in data)
    assert counts=={"input_seal":1,"gradient_seal":1,"trained_model":6,
        "readout":6*32,"coarse_margin":6*32,"integrity_gate":1},counts
    g=next(x for x in data if x["stage"]=="gradient_seal")
    assert g["original_default_native_train_loss"]==g["original_research_copy_train_loss"]>0
    assert g["source_gradient_nonzero"]>0
    assert g["native_default_gate_gradient_raw_nonzero"]>=g["native_default_gate_gradient_normalized_nonzero"]>=0
    assert g["native_default_coarse_gradient_raw_nonzero"]>=g["native_default_coarse_gradient_normalized_nonzero"]>=0
    assert g["gradient_divisor"]==4 and not g["source_address_gradient"]
    assert all(len(g[k])==64 for k in ("source_gradient_sha256","gate_gradient_sha256","coarse_gradient_sha256"))
    models={x["arm"]:x for x in data if x["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        assert all(m[k]>0 for k in (
            "original_source_train8_ntp","original_source_train8_coarse_loss",
            "original_source_train8_fine_loss","article1_heldout_ntp","novel16_heldout_ntp",
            "ordinary_heldout_ntp","ordinary_calibration_secondary_ntp"))
        assert m["original_source_train8_ntp"]==m["original_source_train8_coarse_loss"]+m["original_source_train8_fine_loss"]
        assert len(m["original_wqwk_sha256"])==64
        for stem in ("copy_gate_parameter","coarse_readout_parameter"):
            n=m[f"{stem}_changed_count_vs_original"]
            l1=int(m[f"{stem}_l1_vs_original"])
            assert n>=0 and l1>=n
    assert models["zero"]["copy_gate_parameter_changed_count_vs_original"]==0
    readout={}
    coarse={}
    for x in data:
        if x["stage"] not in ("readout","coarse_margin"):continue
        assert x["arm"] in ARMS and x["panel"] in PANELS
        assert x["row_id"] in range(16)
        key=(x["arm"],x["panel"],x["row_id"])
        c=x["source_context"]
        if x["panel"]=="s25_exposed":assert c["article"]==x["row_id"]//8
        else:
            assert c["article"]==2+x["row_id"]//4
            assert c["reverse"]==(x["row_id"]%4>=2)
            assert c["side"]==x["row_id"]%2
        if x["stage"]=="readout":
            check_vote(x)
            assert key not in readout
            readout[key]=x
        else:
            margin_audit(x)
            assert key not in coarse
            coarse[key]=x
    expected={(a,p,i) for a in ARMS for p in PANELS for i in range(16)}
    assert set(readout)==set(coarse)==expected
    for key in expected:
        item=readout[key];cm=coarse[key]
        assert cm["original_full_next_token_loss"]==item["native_full_loss"]
        assert cm["original_coarse_loss"]==item["native_coarse_loss"]
        assert cm["original_fine_loss"]==item["native_fine_loss"]
        assert cm["original_gold_positive"]==item["gold_source_positive"]
        assert cm["original_gold_copy_vote_positive"]==(item["gold_target_copy_slot_weight"]>0)
        assert cm["original_greedy_correct"]==item["greedy_correct"]
        assert cm["source_context"]==item["source_context"]
        assert cm["selected_coarse_cell"]==item["chosen_coarse"]
        assert cm["target_coarse_cell"]==item["target_coarse"]
    for arm in ARMS:
        e=[readout[(arm,"s25_exposed",i)] for i in range(16)]
        novel=[readout[(arm,"novel_unseen_context",i)] for i in range(16)]
        assert sum(x["native_full_loss"] for x in e if x["article"]==0)==models[arm]["original_source_train8_ntp"]
        assert sum(x["native_coarse_loss"] for x in e if x["article"]==0)==models[arm]["original_source_train8_coarse_loss"]
        assert sum(x["native_fine_loss"] for x in e if x["article"]==0)==models[arm]["original_source_train8_fine_loss"]
        assert sum(x["native_full_loss"] for x in e if x["article"]==1)==models[arm]["article1_heldout_ntp"]
        assert sum(x["native_full_loss"] for x in novel)==models[arm]["novel16_heldout_ntp"]
    integrity=next(x for x in data if x["stage"]=="integrity_gate")
    assert integrity=={"stage":"integrity_gate",
        "native_arms_completed":6,"native_steps_per_arm":128,
        "original_readout_observations":6*32,
        "source_address_gradient":False,"s21_test_opened":False,
        "default_gate_gradient_nonzero":g["native_default_gate_gradient_normalized_nonzero"],
        "default_coarse_gradient_nonzero":g["native_default_coarse_gradient_normalized_nonzero"],
        "original_full_native_loss_parity_required":True}
    totals={arm:recap([readout[(arm,p,i)] for p in PANELS for i in range(16)])
            for arm in ARMS}
    by_panel={arm:{p:recap([readout[(arm,p,i)] for i in range(16)]) for p in PANELS} for arm in ARMS}
    reciprocity={arm:{p:episodes([readout[(arm,p,i)] for i in range(16)]) for p in PANELS} for arm in ARMS}
    classes={arm:dict(collections.Counter(coarse[(arm,p,i)]["classification"]
            for p in PANELS for i in range(16))) for arm in ARMS}
    ordinary_zero=models["zero"]["ordinary_heldout_ntp"]
    # S53-ORDER full-qualification asks for a reversed source-gradient arm,
    # but its frozen six-arm grid did not actually register one. Never
    # claim this unmeasured criterion passed. Do not rerun or change protocol.
    reversal_arm_registered_and_measured=("source_reverse" in models)
    base=models["source_wqwk"]
    basemetric=totals["source_wqwk"]
    gates={}
    for arm in ("gate_only","gate_plus_wqwk","coarse_only","coarse_plus_wqwk"):
        item=models[arm]
        metric=totals[arm]
        training=item["original_source_train8_ntp"]<models["zero"]["original_source_train8_ntp"]
        coarse_progress=item["original_source_train8_coarse_loss"]<models["zero"]["original_source_train8_coarse_loss"]
        gate_reach=(arm.startswith("gate_") and
            g["native_default_gate_gradient_normalized_nonzero"]>0 and
            item["copy_gate_parameter_changed_count_vs_original"]>models["zero"]["copy_gate_parameter_changed_count_vs_original"] and
            coarse_progress)
        coarse_reach=(arm.startswith("coarse_") and
            g["native_default_coarse_gradient_normalized_nonzero"]>0 and
            item["coarse_readout_parameter_changed_count_vs_original"]!=models["zero"]["coarse_readout_parameter_changed_count_vs_original"] and
            coarse_progress)
        domain=item["article1_heldout_ntp"]<=base["article1_heldout_ntp"] and item["novel16_heldout_ntp"]<=base["novel16_heldout_ntp"]
        ordinary=item["ordinary_heldout_ntp"]<=ordinary_zero
        selection=metric["greedy_correct"]>basemetric["greedy_correct"] and metric["correct_coarse"]>basemetric["correct_coarse"]
        reciprocal=reciprocity[arm]["s25_exposed"]["article1_reciprocal_greedy"]>=2
        novel=by_panel[arm]["novel_unseen_context"]["greedy_correct"]>=4
        learned=training and selection and domain and ordinary and reciprocal and novel and reversal_arm_registered_and_measured
        gates[arm]={
            "gate_reachability":gate_reach,"coarse_reachability":coarse_reach,
            "source_train_original_ntp_below_zero":training,
            "source_train_original_coarse_loss_below_zero":coarse_progress,
            "greedy_and_coarse_selection_improvement_vs_source_wqwk":selection,
            "article1_novel_heldout_no_worse_than_source_wqwk":domain,
            "ordinary_heldout_no_worse_than_zero":ordinary,
            "article1_two_reciprocal_greedy_episodes":reciprocal,
            "at_least_four_novel_greedy":novel,
            "full_semantic_learning":learned,
            "coarse_wins_delta_vs_source_wqwk":metric["correct_coarse"]-basemetric["correct_coarse"],
            "greedy_delta_vs_source_wqwk":metric["greedy_correct"]-basemetric["greedy_correct"],
            "ordinary_heldout_loss_delta_vs_zero":item["ordinary_heldout_ntp"]-ordinary_zero,
            "article1_heldout_delta_vs_source_wqwk":item["article1_heldout_ntp"]-base["article1_heldout_ntp"],
            "novel_heldout_delta_vs_source_wqwk":item["novel16_heldout_ntp"]-base["novel16_heldout_ntp"]
        }
    out={
        "schema":"ncq001s53/independent-audit/1",
        "receipt_sha256":sha(args.receipt),"receipt_rows":len(data),"stages":dict(counts),
        "original_checkpoint_tokenizer_sha256_verified":True,
        "original_s21_test_sealed":True,"no_source_address_training":True,
        "original_native_all64_coarse_and_chosen_fine_score_parity_verified":True,
        "original_full_native_loss_greedy_parity_verified":True,
        "all_192_all64_integer_routing_factor_diagnostics_verified":True,
        "all_six_128step_native_adamw_trajectories_recorded":True,
        "native_gradient_summary":g,"trained_model_original_ntp":models,
        "source_copy_and_readout_metrics":totals,
        "by_panel":by_panel,"reciprocal":reciprocity,
        "coarse_routing_classes":classes,
        "learning_gates":gates,
        "any_native_gate_reachability":any(x["gate_reachability"] for x in gates.values()),
        "any_native_coarse_reachability":any(x["coarse_reachability"] for x in gates.values()),
        "any_fully_qualified_semantic_learning":any(x["full_semantic_learning"] for x in gates.values()),
        "preregistered_source_reverse_comparison_missing_from_six_arm_grid":not reversal_arm_registered_and_measured,
        "full_qualification_reversal_clause_evaluable":reversal_arm_registered_and_measured,
        "new_checkpoint_promoted":False,
        "native_full_backward_not_independently_derived":True,
        "gate_param_movement_relative_to_original_not_full_stepmatched_bytes":True
    }
    Path(args.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in (
        "source_copy_and_readout_metrics","by_panel","reciprocal","coarse_routing_classes")},indent=2,sort_keys=True))
if __name__=="__main__":run()
