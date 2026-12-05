#!/usr/bin/env python3
"""Independent S54 original native fine-head context-vs-ordinary gradients and prespecified gate audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","source_reverse","source_wqwk","source_coarse","source_coarse_fine","source_coarse_ordinary_fine","source_coarse_fine_ordinary_quarter")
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


def main():
    ap=argparse.ArgumentParser()
    for k in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(k)
    args=ap.parse_args()
    data=[json.loads(x) for x in Path(args.receipt).read_text().splitlines() if x.strip()]
    assert data and data[0]["stage"]=="input_seal"
    h=data[0]
    assert h["schema"]=="ncq001s54/native-fine-source-ordinary/1"
    assert sha(args.checkpoint)==h["model_sha256"]==M
    assert sha(args.tokenizer)==h["tokenizer_sha256"]==T
    assert not h["s21_test_opened"] and not h["source_address_training"]
    assert h["production_forward_unchanged"] and not h["checkpoint_written"]
    assert tuple(h["arms"])==ARMS and h["native_steps"]==128
    assert (h["seed"],h["lr_q8"],h["wd_shift"],h["eps"])==(54,512,20,16)
    assert (h["original_source_train8"],h["original_article1_eval8"],h["novel16"],
        h["ordinary_heldout4"],h["ordinary_calibration_train4"])==(8,8,16,4,4)
    assert tuple(h["ordinary_heldout_texts"])==ORDINARY
    assert tuple(h["ordinary_calibration_texts"])==CALIBRATION
    assert set(CALIBRATION).isdisjoint(ORDINARY)
    assert len(h["novel_contexts"])==16
    assert [v["index"] for v in h["novel_contexts"]]==list(range(16))
    assert len(set(v["sha256"] for v in h["novel_contexts"]))==16
    assert h["original_source_labels_next_token_only"] and h["original_all64_score_parity_required"]
    counts=collections.Counter(x["stage"] for x in data)
    assert counts=={"input_seal":1,"gradient_seal":1,"trained_model":7,
        "readout":7*32,"coarse_margin":7*32,"integrity_gate":1},counts
    grad=next(x for x in data if x["stage"]=="gradient_seal")
    assert grad["original_source_train_loss"]>0 and grad["original_ordinary_calibration_train_loss"]>0
    assert grad["gradient_divisor"]==4 and not grad["gold_source_address_gradient"]
    assert all(grad[k]>0 for k in ("source_wqwk_nonzero","coarse_head_nonzero",
                                      "fine_head_nonzero","ordinary_fine_head_nonzero"))
    assert all(len(grad[k])==64 for k in ("source_wqwk_sha256","coarse_sha256",
                                         "fine_sha256","ordinary_fine_sha256"))
    models={x["arm"]:x for x in data if x["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        assert all(m[k]>0 for k in ("original_train8_ntp","original_train8_coarse_loss",
            "original_train8_fine_loss","article1_heldout_ntp","novel16_heldout_ntp",
            "ordinary_independent_heldout_ntp","ordinary_calibration_in_sample_ntp"))
        assert m["original_train8_ntp"]==m["original_train8_coarse_loss"]+m["original_train8_fine_loss"]
        assert m["fine_param_changed_from_original"]>=0 and m["coarse_param_changed_from_original"]>=0
        assert int(m["fine_param_l1_original"])>=m["fine_param_changed_from_original"]
        assert int(m["coarse_param_l1_original"])>=m["coarse_param_changed_from_original"]
        assert len(m["wqwk_sha256"])==64
    readouts={}
    margins={}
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
            assert key not in readouts
            readouts[key]=x
        else:
            margin_audit(x)
            assert key not in margins
            margins[key]=x
    expected={(a,p,i) for a in ARMS for p in PANELS for i in range(16)}
    assert set(readouts)==set(margins)==expected
    for key in expected:
        a=readouts[key];c=margins[key]
        assert c["original_full_next_token_loss"]==a["native_full_loss"]
        assert c["original_coarse_loss"]==a["native_coarse_loss"]
        assert c["original_fine_loss"]==a["native_fine_loss"]
        assert c["original_gold_positive"]==a["gold_source_positive"]
        assert c["original_gold_copy_vote_positive"]==(a["gold_target_copy_slot_weight"]>0)
        assert c["original_greedy_correct"]==a["greedy_correct"]
        assert c["source_context"]==a["source_context"]
        assert c["selected_coarse_cell"]==a["chosen_coarse"]
        assert c["target_coarse_cell"]==a["target_coarse"]
    for arm in ARMS:
        e=[readouts[(arm,"s25_exposed",i)] for i in range(16)]
        novel=[readouts[(arm,"novel_unseen_context",i)] for i in range(16)]
        assert sum(x["native_full_loss"] for x in e if x["article"]==0)==models[arm]["original_train8_ntp"]
        assert sum(x["native_coarse_loss"] for x in e if x["article"]==0)==models[arm]["original_train8_coarse_loss"]
        assert sum(x["native_fine_loss"] for x in e if x["article"]==0)==models[arm]["original_train8_fine_loss"]
        assert sum(x["native_full_loss"] for x in e if x["article"]==1)==models[arm]["article1_heldout_ntp"]
        assert sum(x["native_full_loss"] for x in novel)==models[arm]["novel16_heldout_ntp"]
    integrity=next(x for x in data if x["stage"]=="integrity_gate")
    assert integrity=={"stage":"integrity_gate","native_arms_completed":7,
        "native_steps_per_arm":128,"original_model_evaluation_readouts":7*32,
        "source_memory_address_training":False,"ordinary_calibration_heldout_disjoint":True,
        "reverse_arm_present":True,"s21_test_opened":False}
    totals={a:recap([readouts[(a,p,i)] for p in PANELS for i in range(16)])
            for a in ARMS}
    panel={a:{p:recap([readouts[(a,p,i)] for i in range(16)]) for p in PANELS} for a in ARMS}
    reciprocity={a:{p:episodes([readouts[(a,p,i)] for i in range(16)]) for p in PANELS} for a in ARMS}
    classes={a:dict(collections.Counter(margins[(a,p,i)]["classification"]
        for p in PANELS for i in range(16))) for a in ARMS}
    zero=models["zero"]
    reverse=models["source_reverse"]
    baseline=models["source_coarse"]
    baseline_metrics=totals["source_coarse"]
    fine=models["source_coarse_fine"]
    fine_metrics=totals["source_coarse_fine"]
    fine_reach=(grad["fine_head_nonzero"]>0 and
        fine["fine_param_changed_from_original"]>zero["fine_param_changed_from_original"] and
        fine["original_train8_fine_loss"]<baseline["original_train8_fine_loss"])
    output_gain=(fine_metrics["greedy_correct"]>baseline_metrics["greedy_correct"] and
        fine_metrics["gold_positive"]>=baseline_metrics["gold_positive"] and
        fine_metrics["gold_copy_slot_positive"]>=baseline_metrics["gold_copy_slot_positive"])
    reverse_complete=reverse["original_train8_ntp"]>fine["original_train8_ntp"]
    joint_arms=("source_coarse_fine","source_coarse_ordinary_fine","source_coarse_fine_ordinary_quarter")
    gates={}
    for arm in joint_arms:
        m=models[arm]
        q=totals[arm]
        has_fine=(arm in ("source_coarse_fine","source_coarse_fine_ordinary_quarter"))
        train=m["original_train8_ntp"]<zero["original_train8_ntp"] and m["original_train8_ntp"]<reverse["original_train8_ntp"]
        reciprocal=reciprocity[arm]["s25_exposed"]["article1_reciprocal_greedy"]>=2
        novel=panel[arm]["novel_unseen_context"]["greedy_correct"]>=4
        # Original S54-ORDER also demands success across both queried sides and source orders.
        nr=[readouts[(arm,"novel_unseen_context",i)] for i in range(16)]
        both_orders=all(any(x["greedy_correct"] and x["reverse"]==r for x in nr) for r in (False,True))
        both_sides=all(any(x["greedy_correct"] and x["queried_side"]==s for x in nr) for s in (0,1))
        ordinary=m["ordinary_independent_heldout_ntp"]<=zero["ordinary_independent_heldout_ntp"]
        domain=m["article1_heldout_ntp"]<=baseline["article1_heldout_ntp"] and m["novel16_heldout_ntp"]<=baseline["novel16_heldout_ntp"]
        learned=train and reverse_complete and reciprocal and novel and both_orders and both_sides and ordinary and domain and output_gain
        gates[arm]={
            "fine_credit_source_branch":has_fine,
            "source_train_improves_vs_zero_and_reverse":train,
            "article1_reciprocal_greedy_at_least_two":reciprocal,
            "novel_greedy_at_least_four":novel,
            "novel_success_both_orders":both_orders,
            "novel_success_both_queried_sides":both_sides,
            "ordinary_independent_heldout_nondegradation":ordinary,
            "article1_novel_ntp_nondegradation_vs_source_coarse":domain,
            "full_semantic_learning":learned,
            "greedy_delta_vs_source_coarse":q["greedy_correct"]-baseline_metrics["greedy_correct"],
            "correct_coarse_delta_vs_source_coarse":q["correct_coarse"]-baseline_metrics["correct_coarse"],
            "ordinary_heldout_delta_vs_zero":m["ordinary_independent_heldout_ntp"]-zero["ordinary_independent_heldout_ntp"],
            "article1_ntp_delta_vs_source_coarse":m["article1_heldout_ntp"]-baseline["article1_heldout_ntp"],
            "novel_ntp_delta_vs_source_coarse":m["novel16_heldout_ntp"]-baseline["novel16_heldout_ntp"]
        }
    out={"schema":"ncq001s54/independent-audit/1",
        "receipt_sha256":sha(args.receipt),"receipt_rows":len(data),"stages":dict(counts),
        "checkpoint_tokenizer_hashes_verified":True,"original_s21_test_sealed":True,
        "ordinary_calibration_heldout_disjoint":True,
        "all_seven_128step_native_adamw_arms_verified":True,
        "all_224_original_readouts_all64_score_and_loss_parity":True,
        "all_224_original_all64_margin_recomputed":True,
        "reverse_arm_native_control_complete":True,
        "fine_native_original_gradient_reachability":fine_reach,
        "actual_greedy_gain_with_source_coarse_fine":output_gain,
        "source_train_beats_reverse":reverse_complete,
        "native_gradient_summary":grad,
        "trained_model_original_ntp":models,
        "real_original_source_copy_and_readout_metrics":totals,
        "by_panel":panel,"reciprocal":reciprocity,"coarse_error_classes":classes,
        "predeclared_learning_gates":gates,
        "any_fully_qualified_semantic_learning":any(x["full_semantic_learning"] for x in gates.values()),
        "new_checkpoint_promoted":False,
        "full_native_butterfly_backward_independently_derived":False}
    Path(args.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in (
        "real_original_source_copy_and_readout_metrics","by_panel","reciprocal","coarse_error_classes")},indent=2,sort_keys=True))
if __name__=="__main__":main()
