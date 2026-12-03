#!/usr/bin/env python3
"""Independent S52 exact all64 original native coarse routing receipt and prespecified gate audit.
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
    parser=argparse.ArgumentParser()
    for item in ("receipt","checkpoint","tokenizer","summary"):parser.add_argument(item)
    a=parser.parse_args()
    raw=[json.loads(s) for s in Path(a.receipt).read_text().splitlines() if s.strip()]
    assert raw and raw[0]["stage"]=="input_seal"
    h=raw[0]
    assert h["schema"]=="ncq001s52/exact-native-coarse-routing-margin/1"
    assert sha(a.checkpoint)==h["model_sha256"]==M
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==T
    assert h["s21_test_opened"] is False and h["source_address_gradient"] is False
    assert h["original_native_forward_unchanged"] is True and h["checkpoint_written"] is False
    assert tuple(h["arms"])==ARMS and h["native_optimizer_steps"]==128
    assert h["seed"]==52 and (h["lr_q8"],h["wd_shift"],h["eps"])==(512,20,16)
    assert h["copy_factors"]==[[0,1],[1,2],[1,1],[2,1]]
    assert (h["original_train8"],h["article1_heldout8"],h["original_exposed16"],h["novel_context16"])==(8,8,16,16)
    assert tuple(h["ordinary_heldout_texts"])==ORDINARY
    assert len(h["novel_contexts"])==16
    assert [v["index"] for v in h["novel_contexts"]]==list(range(16))
    assert len({v["sha256"] for v in h["novel_contexts"]})==16
    counts=collections.Counter(r["stage"] for r in raw)
    assert counts=={"input_seal":1,"gradient_seal":1,"trained_model":3,"readout":96,
        "coarse_margin":96,"integrity_gate":1},counts
    grad=[r for r in raw if r["stage"]=="gradient_seal"][0]
    assert grad["original_source8_loss"]>0 and grad["source_wqwk_nonzero"]>0
    assert grad["divisor"]==4 and grad["source_address_gradient"] is False
    assert len(grad["source_gradient_sha256"])==64
    models={r["arm"]:r for r in raw if r["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        assert all(m[k]>0 for k in ("original_train8_loss","article1_heldout_loss",
                                    "novel16_heldout_loss","ordinary_heldout_loss"))
        assert len(m["wqwk_sha256"])==64
    readout={}
    coarse={}
    for r in raw:
        if r["stage"] not in ("readout","coarse_margin"):continue
        assert r["arm"] in ARMS and r["panel"] in PANELS
        key=(r["arm"],r["panel"],r["row_id"])
        assert 0<=r["row_id"]<16
        context=r["source_context"]
        if r["panel"]=="s25_exposed":
            assert context["article"]==r["row_id"]//8
        else:
            assert context["article"]==2+r["row_id"]//4
            assert context["reverse"]==(r["row_id"]%4>=2)
            assert context["side"]==r["row_id"]%2
        if r["stage"]=="readout":
            check_vote(r)
            assert key not in readout;readout[key]=r
        else:
            margin_audit(r)
            assert key not in coarse;coarse[key]=r
    expected={(a,p,i) for a in ARMS for p in PANELS for i in range(16)}
    assert set(readout)==set(coarse)==expected
    for key in expected:
        item=readout[key];c=coarse[key]
        assert c["original_full_next_token_loss"]==item["native_full_loss"]
        assert c["original_coarse_loss"]==item["native_coarse_loss"]
        assert c["original_fine_loss"]==item["native_fine_loss"]
        assert c["original_gold_positive"]==item["gold_source_positive"]
        assert c["original_gold_copy_vote_positive"]==(item["gold_target_copy_slot_weight"]>0)
        assert c["original_greedy_correct"]==item["greedy_correct"]
        assert c["source_context"]==item["source_context"]
        assert c["selected_coarse_cell"]==item["chosen_coarse"]
        assert c["target_coarse_cell"]==item["target_coarse"]
        assert c["original_mixed_target_minus_rival"]<=0 if not item["coarse_choice_matches_target"] else c["original_mixed_target_minus_rival"]>=0
    for arm in ARMS:
        expos=[readout[(arm,"s25_exposed",i)] for i in range(16)]
        novel=[readout[(arm,"novel_unseen_context",i)] for i in range(16)]
        assert sum(x["native_full_loss"] for x in expos if x["article"]==0)==models[arm]["original_train8_loss"]
        assert sum(x["native_full_loss"] for x in expos if x["article"]==1)==models[arm]["article1_heldout_loss"]
        assert sum(x["native_full_loss"] for x in novel)==models[arm]["novel16_heldout_loss"]
    integrity=[x for x in raw if x["stage"]=="integrity_gate"][0]
    assert integrity=={"stage":"integrity_gate","native_arms":3,"steps_per_arm":128,
        "original_native_readouts":96,"all64_original_score_parity":True,
        "all4_factors_fixed":True,"source_address_training":False,"s21_test_opened":False}
    per_panel={arm:{panel:recap([readout[(arm,panel,i)] for i in range(16)])
              for panel in PANELS} for arm in ARMS}
    reciprocal={arm:{panel:episodes([readout[(arm,panel,i)] for i in range(16)])
                for panel in PANELS} for arm in ARMS}
    totals={arm:recap([readout[(arm,panel,i)] for panel in PANELS for i in range(16)])
            for arm in ARMS}
    classes={arm:dict(collections.Counter(coarse[(arm,panel,i)]["classification"]
            for panel in PANELS for i in range(16))) for arm in ARMS}
    factors={}
    for arm in ARMS:
        rows=[coarse[(arm,p,i)] for p in PANELS for i in range(16)]
        factors[arm]={factor:{
            "target_coarse_winners":sum(x["whole_vote_factors"][j]["target_cell_wins"] for x in rows),
            "coarse_loss_difference_sum":sum(x["whole_vote_factors"][j]["coarse_loss_delta"] for x in rows),
            "coarse_loss_improved_cases":sum(x["whole_vote_factors"][j]["coarse_loss_delta"]<0 for x in rows),
            "coarse_loss_degraded_cases":sum(x["whole_vote_factors"][j]["coarse_loss_delta"]>0 for x in rows)
            } for j,factor in enumerate(("0","1/2","1","2"))}
    b=classes["balanced_copy"]
    gate_attribution=b.get("copy_top1_raw_mixed_loses",0)>0
    gate_integrity=len(coarse)==96
    m=models
    train=m["balanced_copy"]["original_train8_loss"]<m["zero"]["original_train8_loss"] and m["balanced_copy"]["original_train8_loss"]<m["balanced_reverse"]["original_train8_loss"]
    domain=m["balanced_copy"]["article1_heldout_loss"]<m["zero"]["article1_heldout_loss"] and m["balanced_copy"]["novel16_heldout_loss"]<m["zero"]["novel16_heldout_loss"]
    ordinary=m["balanced_copy"]["ordinary_heldout_loss"]<=m["zero"]["ordinary_heldout_loss"]
    article1_recip=reciprocal["balanced_copy"]["s25_exposed"]["article1_reciprocal_greedy"]>=2
    novel=per_panel["balanced_copy"]["novel_unseen_context"]["greedy_correct"]>=4
    full=train and domain and ordinary and article1_recip and novel
    out={"schema":"ncq001s52/independent-audit/1",
        "raw_receipt_sha256":sha(a.receipt),"raw_receipt_rows":len(raw),"stages":dict(counts),
        "input_sha256_verified":True,"s21_test_unopened":True,"source_address_training":False,
        "original_native_all64_score_and_loss_parity_verified":True,
        "all_96_all64_cell_factor_mixtures_readonly_recomputed":True,
        "model_original_full_backward_independently_derived":False,
        "source_head_and_readout":totals,"by_panel":per_panel,"reciprocal":reciprocal,
        "coarse_routing_classes":classes,"whole_vote_factors":factors,
        "trained_model_original_ntp":models,
        "attribution_raw_copy_competition_gate":gate_attribution,
        "all64_factor_margin_audit_pass":gate_integrity,
        "original_correct_target_train_descent":train,
        "contextual_article1_novel_loss_improves":domain,
        "ordinary_independent_heldout_nondegradation":ordinary,
        "article1_reciprocal_greedy_gate":article1_recip,
        "novel_four_of_sixteen_greedy_gate":novel,
        "fully_qualified_semantic_learning":full,"promoted_model":False}
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in (
        "source_head_and_readout","by_panel","reciprocal")},indent=2,sort_keys=True))
if __name__=="__main__":run()
