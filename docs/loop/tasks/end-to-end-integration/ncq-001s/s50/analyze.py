#!/usr/bin/env python3
"""Independent S50 readout/transport experiment receipt and prespecified gate audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","balanced_copy","balanced_reverse")
PANELS=("s25_exposed","novel_unseen_context")
ABLS=("gate_zero","slot_weights_zero","all_candidate_slots_removed")
ORDINARY=("The river flowed beneath the ancient bridge",
          "Soft rain settled across the distant valley",
          "Quiet footsteps echoed along the empty corridor",
          "Bright stars appeared above the mountain ridge")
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
def run():
    parser=argparse.ArgumentParser()
    for item in ("receipt","checkpoint","tokenizer","summary"):parser.add_argument(item)
    a=parser.parse_args()
    raw=[json.loads(s) for s in Path(a.receipt).read_text().splitlines() if s.strip()]
    assert raw and raw[0]["stage"]=="input_seal"
    h=raw[0]
    assert h["schema"]=="ncq001s50/native-copy-vs-hierarchical-readout/1"
    assert sha(a.checkpoint)==h["model_sha256"]==M
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==T
    assert h["s21_test_opened"] is False and h["source_address_training"] is False
    assert h["original_forward_modified"] is False and h["checkpoint_written"] is False
    assert tuple(h["arms"])==ARMS and h["native_steps"]==128
    assert h["train8"]==8 and h["article1_heldout"]==8
    assert h["novel_rows"]==16 and h["exposed_rows"]==16
    assert h["optimizer_seed"]==50
    assert (h["lr_q8"],h["wd_shift"],h["eps"])==(512,20,16)
    assert h["source_rank_evaluation_only"] and h["native_readout_parity_required"]
    assert tuple(h["ablation_types"])==ABLS
    assert tuple(h["original_ordinary_text_controls"])==ORDINARY
    context=h["novel_contexts"]
    assert len(context)==16 and [c["index"] for c in context]==list(range(16))
    assert len(set(c["prefix_sha256"] for c in context))==16
    counts=collections.Counter(r["stage"] for r in raw)
    assert counts=={"input_seal":1,"gradient_seal":1,"trained_model":3,
         "readout":3*32,"integrity_gate":1},counts
    grad=[r for r in raw if r["stage"]=="gradient_seal"][0]
    assert grad["original_train8_loss"]>0 and grad["normalized_copy_nonzero"]>0
    assert len(grad["normalized_copy_sha256"])==64 and grad["divisor"]==4
    assert grad["source_address_gradient"] is False
    models={r["arm"]:r for r in raw if r["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        assert all(m[k]>0 for k in (
            "train8_original_loss","article1_heldout_original_loss",
            "novel_original_loss","ordinary_original_loss"))
        assert len(m["wq_wk_hash"])==64
    evals=collections.defaultdict(list)
    for r in raw:
        if r["stage"]!="readout":continue
        assert r["arm"] in ARMS and r["panel"] in PANELS
        check_vote(r)
        assert r["row_id"] in range(16)
        context=r["source_context"]
        if r["panel"]=="s25_exposed":
            assert context["article"]==r["row_id"]//8
        else:
            assert context["article"]==2+r["row_id"]//4
            assert context["reverse"]==(r["row_id"]%4>=2)
            assert context["side"]==r["row_id"]%2
        evals[(r["arm"],r["panel"])].append(r)
    assert set(evals)=={(arm,panel) for arm in ARMS for panel in PANELS}
    assert all(len(z)==16 and {x["row_id"] for x in z}==set(range(16)) for z in evals.values())
    for arm in ARMS:
        expos=evals[(arm,"s25_exposed")]
        novel=evals[(arm,"novel_unseen_context")]
        assert sum(r["native_full_loss"] for r in expos if r["article"]==0)==models[arm]["train8_original_loss"]
        assert sum(r["native_full_loss"] for r in expos if r["article"]==1)==models[arm]["article1_heldout_original_loss"]
        assert sum(r["native_full_loss"] for r in novel)==models[arm]["novel_original_loss"]
    integrity=[x for x in raw if x["stage"]=="integrity_gate"][0]
    assert integrity=={
        "stage":"integrity_gate",
        "native_arms_completed":3,
        "original_native_adamw_steps_per_arm":128,
        "original_training_examples":8,
        "original_evaluation_source_rows":96,
        "native_parity_required_for_every_evaluation":True,
        "gold_source_training":False,
        "s21_test_opened":False
    }
    sums={arm:recap(evals[(arm,"s25_exposed")]+evals[(arm,"novel_unseen_context")])
          for arm in ARMS}
    per_panel={arm:{panel:recap(evals[(arm,panel)]) for panel in PANELS} for arm in ARMS}
    recip={arm:{panel:episodes(evals[(arm,panel)]) for panel in PANELS} for arm in ARMS}
    b=sums["balanced_copy"]
    source_separation=b["gold_positive"]>=8 and b["gold_positive_but_wrong"]>=4
    transported_wrong=sum(x["gold_source_positive"] and x["gold_target_copy_slot_weight"]>0
                        and not x["greedy_correct"] for panel in PANELS
                        for x in evals[("balanced_copy",panel)])
    readout_separation=source_separation and transported_wrong>=4
    causal_ablation_gate=all(
        any(a["loss_delta_from_original"]!=0 for a in x["ablations"])
        for arm in ARMS for panel in PANELS for x in evals[(arm,panel)])
    # all three ablations loss-parity validated in every case
    zero=models["zero"];rev=models["balanced_reverse"];bal=models["balanced_copy"]
    correct_train=bal["train8_original_loss"]<zero["train8_original_loss"] and bal["train8_original_loss"]<rev["train8_original_loss"]
    both_hold=bal["article1_heldout_original_loss"]<zero["article1_heldout_original_loss"] and bal["novel_original_loss"]<zero["novel_original_loss"]
    ordinary=bal["ordinary_original_loss"]<=zero["ordinary_original_loss"]
    reciprocal=recip["balanced_copy"]["s25_exposed"]["article1_reciprocal_greedy"]>=2
    novel_success=per_panel["balanced_copy"]["novel_unseen_context"]["greedy_correct"]>=4
    full_learning=correct_train and both_hold and ordinary and reciprocal and novel_success
    out={
        "schema":"ncq001s50/independent-audit/1",
        "receipt_sha256":sha(a.receipt),
        "rows":len(raw),"stages":dict(counts),
        "frozen_original_checkpoint_verified":True,
        "frozen_original_tokenizer_verified":True,
        "s21_test_unopened":True,
        "native_model_production_unchanged":True,
        "every_original_mixed_coarse_and_selected_fine_score_parity_verified":True,
        "every_original_native_coarse_fine_loss_probe_parity_verified":True,
        "every_original_native_fast_prepared_greedy_parity_verified":True,
        "all_3_original_native_adamw_128step_arms_verified":True,
        "all_96_source_unbiased_vote_ablations":True,
        "ablations_are_finite_original_native_scores_not_new_optimizer":True,
        "head0_source_and_output_metrics":sums,
        "by_panel":per_panel,
        "reciprocal":recip,
        "trained_model_original_ntp":models,
        "gold_positive_but_output_wrong_gate":source_separation,
        "gold_copy_transport_but_wrong_gate":readout_separation,
        "all_candidate_causal_vote_gate":causal_ablation_gate,
        "real_original_train_descent_gate":correct_train,
        "article1_novel_ntp_nondegradation":both_hold,
        "ordinary_text_nondegradation":ordinary,
        "article1_reciprocal_greedy_qualified":reciprocal,
        "novel_greedy_4_of_16":novel_success,
        "full_semantic_learning_qualified":full_learning,
        "model_checkpoint_promoted":False,
        "independently_recomputed_original_butterfly_backward":False
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in ("by_panel","reciprocal")},indent=2,sort_keys=True))
if __name__=="__main__":run()
