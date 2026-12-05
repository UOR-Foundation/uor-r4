#!/usr/bin/env python3
"""Independent S51 original source-vs-ordinary Pareto receipt and prespecified gate audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","source_only","source_plus_ordinary_quarter","source_plus_ordinary_equal","ordinary_only","source_reverse")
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

def run():
    parser=argparse.ArgumentParser()
    for item in ("receipt","checkpoint","tokenizer","summary"):parser.add_argument(item)
    a=parser.parse_args()
    raw=[json.loads(s) for s in Path(a.receipt).read_text().splitlines() if s.strip()]
    assert raw and raw[0]["stage"]=="input_seal"
    h=raw[0]
    assert h["schema"]=="ncq001s51/coarse-source-ordinary-pareto/1"
    assert sha(a.checkpoint)==h["model_sha256"]==M
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==T
    assert h["s21_test_opened"] is False and h["source_address_gradient"] is False
    assert h["original_forward_untouched"] and not h["checkpoint_promoted"]
    assert tuple(h["arms"])==ARMS and h["original_optimizer_steps"]==128
    assert h["adam_seed"]==51 and (h["lr_q8"],h["wd_shift"],h["eps"])==(512,20,16)
    assert h["original_source_train8"]==8 and h["original_article1_eval8"]==8
    assert tuple(h["ordinary_training_texts"])==CALIBRATION
    assert tuple(h["ordinary_independent_heldout_texts"])==ORDINARY
    assert set(CALIBRATION).isdisjoint(ORDINARY)
    assert h["ordinary_copy_gradient_divisor"]==4
    assert tuple(h["mixed_ordinary_coefficients"])==("0","1/4","1")
    assert tuple(h["readout_panels"])==PANELS
    assert tuple(h["readout_ablations"])==ABLS
    assert len(h["novel_contexts"])==16
    assert [n["index"] for n in h["novel_contexts"]]==list(range(16))
    assert len({n["sha256"] for n in h["novel_contexts"]})==16
    counts=collections.Counter(r["stage"] for r in raw)
    assert counts=={"input_seal":1,"gradient_seal":1,"trained_model":6,
                    "readout":6*32,"integrity_gate":1},counts
    grad=[r for r in raw if r["stage"]=="gradient_seal"][0]
    assert grad["source_train_loss"]>0 and grad["ordinary_calibration_train_loss"]>0
    assert grad["source_nz"]>0 and grad["ordinary_nz"]>0
    assert (grad["source_divisor"],grad["ordinary_divisor"],
            grad["ordinary_quarter_divisor"])==(4,4,4)
    assert grad["original_target_only"] is True
    assert all(len(grad[k])==64 for k in (
        "source_sha256","ordinary_sha256","quarter_sha256","equal_sha256"))
    assert len(set(grad[k] for k in (
        "source_sha256","ordinary_sha256","quarter_sha256","equal_sha256")))==4
    models={x["arm"]:x for x in raw if x["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        assert all(m[k]>0 for k in (
            "source_train8_original_loss","article1_heldout_original_loss",
            "novel_original_loss","ordinary_calibration_in_sample_loss",
            "ordinary_heldout_original_loss"))
        assert len(m["wq_wk_hash"])==64
    evals=collections.defaultdict(list)
    for x in raw:
        if x["stage"]!="readout":continue
        assert x["arm"] in ARMS and x["panel"] in PANELS
        check_vote(x)
        assert x["row_id"] in range(16)
        context=x["source_context"]
        if x["panel"]=="s25_exposed":
            assert context["article"]==x["row_id"]//8
        else:
            assert context["article"]==2+x["row_id"]//4
            assert context["reverse"]==(x["row_id"]%4>=2)
            assert context["side"]==x["row_id"]%2
        evals[(x["arm"],x["panel"])].append(x)
    assert set(evals)=={(arm,panel) for arm in ARMS for panel in PANELS}
    assert all(len(z)==16 and {x["row_id"] for x in z}==set(range(16))
               for z in evals.values())
    for arm in ARMS:
        expos=evals[(arm,"s25_exposed")]
        novel=evals[(arm,"novel_unseen_context")]
        assert sum(r["native_full_loss"] for r in expos if r["article"]==0)==models[arm]["source_train8_original_loss"]
        assert sum(r["native_full_loss"] for r in expos if r["article"]==1)==models[arm]["article1_heldout_original_loss"]
        assert sum(r["native_full_loss"] for r in novel)==models[arm]["novel_original_loss"]
    integrity=[x for x in raw if x["stage"]=="integrity_gate"][0]
    assert integrity=={
        "stage":"integrity_gate",
        "completed_arms":6,
        "original_native_adamw_steps_per_arm":128,
        "readout_observations":192,
        "original_source_train_rows":8,
        "calibration_ordinary_train_rows":4,
        "independent_ordinary_heldout_rows":4,
        "original_forward_parity_required":True,
        "source_memory_address_training":False,
        "s21_test_opened":False
    }
    sums={arm:recap(evals[(arm,"s25_exposed")]+evals[(arm,"novel_unseen_context")])
          for arm in ARMS}
    per_panel={arm:{panel:recap(evals[(arm,panel)]) for panel in PANELS} for arm in ARMS}
    recip={arm:{panel:episodes(evals[(arm,panel)]) for panel in PANELS} for arm in ARMS}
    source=sums["source_only"]
    zero=models["zero"];base=models["source_only"];reversed=models["source_reverse"]
    joint_arms=("source_plus_ordinary_quarter","source_plus_ordinary_equal")
    gates={}
    for arm in joint_arms:
        x=sums[arm];state=models[arm]
        coarse=x["correct_coarse"]>source["correct_coarse"]
        transport=x["gold_positive"]>=source["gold_positive"] and x["gold_copy_slot_positive"]>=source["gold_copy_slot_positive"]
        ordinary=state["ordinary_heldout_original_loss"]<=zero["ordinary_heldout_original_loss"]
        domains=state["article1_heldout_original_loss"]<=base["article1_heldout_original_loss"] and state["novel_original_loss"]<=base["novel_original_loss"]
        train=state["source_train8_original_loss"]<zero["source_train8_original_loss"] and state["source_train8_original_loss"]<reversed["source_train8_original_loss"]
        reciprocal=recip[arm]["s25_exposed"]["article1_reciprocal_greedy"]>=2
        novel=per_panel[arm]["novel_unseen_context"]["greedy_correct"]>=4
        gates[arm]={
            "coarse_selections_improved_over_source_only":coarse,
            "positive_source_and_copy_vote_preserved":transport,
            "coarse_cell_pareto_pass":coarse and transport,
            "ordinary_heldout_nondegradation":ordinary,
            "article1_novel_source_domain_nondegradation":domains,
            "source_train_loss_below_zero_and_reversal":train,
            "two_reciprocal_article1_greedy_episodes":reciprocal,
            "at_least_four_novel_greedy":novel,
            "qualified_general_learning":coarse and transport and ordinary and domains and train and reciprocal and novel,
            "coarse_cell_difference_vs_source_only":x["correct_coarse"]-source["correct_coarse"],
            "gold_positive_difference_vs_source_only":x["gold_positive"]-source["gold_positive"],
            "gold_copy_vote_difference_vs_source_only":x["gold_copy_slot_positive"]-source["gold_copy_slot_positive"],
            "ordinary_heldout_delta_vs_zero":state["ordinary_heldout_original_loss"]-zero["ordinary_heldout_original_loss"],
            "article1_heldout_delta_vs_source_only":state["article1_heldout_original_loss"]-base["article1_heldout_original_loss"],
            "novel_heldout_delta_vs_source_only":state["novel_original_loss"]-base["novel_original_loss"],
        }
    all_ablations=all(
        len(x["ablations"])==3 and
        any(a["loss_delta_from_original"]!=0 for a in x["ablations"])
        for arm in ARMS for panel in PANELS for x in evals[(arm,panel)])
    out={
        "schema":"ncq001s51/independent-audit/1",
        "receipt_sha256":sha(a.receipt),"rows":len(raw),"stages":dict(counts),
        "original_frozen_checkpoint_and_tokenizer_verified":True,
        "original_s21_test_sealed":True,
        "ordinary_calibration_and_heldout_disjoint":True,
        "full_six_arm_128_native_adamw_check":True,
        "all_192_readout_native_parity_checks":True,
        "all_192_copy_ablation_checks":all_ablations,
        "source_copy_and_readout_metrics":sums,
        "by_panel":per_panel,"reciprocal":recip,
        "trained_model_original_ntp":models,
        "preregistered_joint_pareto_gates":gates,
        "any_joint_coarse_pareto":any(v["coarse_cell_pareto_pass"] for v in gates.values()),
        "any_joint_full_semantic_learning":any(v["qualified_general_learning"] for v in gates.values()),
        "new_checkpoint_promoted":False,
        "auditor_independently_derived_original_backward":False
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in ("by_panel","reciprocal")},indent=2,sort_keys=True))
if __name__=="__main__":run()
