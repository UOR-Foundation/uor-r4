#!/usr/bin/env python3
"""Independent S55 multi-identity reciprocal and broad ordinary heldout and prespecified gate audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","source_reverse","source_wqwk","source_coarse","source_coarse_fine","source_coarse_fine_ordinary_quarter")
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



TRAIN_IDS=(0,2,3)
STRICT_IDS=(1,4,5)
EXTRA_ID=6
EXTRA_ORDINARY=("Evening shadows stretched across the quiet garden",
"A silver train passed through the station",
"Several clouds drifted beyond the ridge",
"The small orchard bloomed after winter",
"Warm sunlight reached the kitchen floor",
"An old notebook rested on the desk",
"The distant harbor welcomed the fishing boats",
"Fresh snow covered the narrow village road",
"A careful artist mixed colors beside the window",
"Beneath the bridge a clear stream flowed",
"A gentle breeze moved the tall grasses",
"Many travelers crossed the stone courtyard")
PANELS_EXPECT={"source_train24":24,"strict_heldout24":24,
               "extra_identity8":8,"lexical_heldout32":32}
ARTICLES_EXPECT={
    "source_train24":TRAIN_IDS,"strict_heldout24":STRICT_IDS,
    "extra_identity8":(EXTRA_ID,),"lexical_heldout32":(1,4,5,6)}
def expected_pairs(panel):
    return [(article,reverse,swap,side)
      for article in ARTICLES_EXPECT[panel]
      for reverse in (False,True)
      for swap in (False,True)
      for side in (0,1)]
def check_episodes(rows,allowed_articles):
    groups=collections.defaultdict(list)
    assert set(x["source_context"]["article"] for x in rows)==set(allowed_articles)
    for row in rows:
        c=row["source_context"]
        groups[(c["article"],c["reverse"],c["swap"])].append(row)
    assert len(groups)==len(allowed_articles)*4
    assert all(len(v)==2 and {x["source_context"]["side"] for x in v}=={0,1}
               for v in groups.values())
    reciprocal=[k for k,v in groups.items() if all(x["greedy_correct"] for x in v)]
    reciprocal_source=[k for k,v in groups.items() if all(x["gold_source_positive"] for x in v)]
    per_identity=collections.Counter(k[0] for k in reciprocal)
    return {
        "episodes":len(groups),
        "fully_reciprocal_greedy_count":len(reciprocal),
        "fully_reciprocal_gold_positive_count":len(reciprocal_source),
        "fully_reciprocal_greedy_keys":[str(k) for k in sorted(reciprocal)],
        "reciprocal_identity_count":len(per_identity),
        "per_identity_reciprocal_greedy":{str(i):per_identity[i] for i in allowed_articles}
    }
def posthoc_presentation_position_diagnostic(rows):
    # Explicitly exploratory: S55 original prereg qualifies reciprocal episodes,
    # not first-vs-second displayed fact accuracy. These annotations are
    # independently recomputed only after the pinned single native run.
    first=[x for x in rows if x["queried_side"]==int(x["reverse"])]
    second=[x for x in rows if x["queried_side"]!=int(x["reverse"])]
    assert len(first)==len(second)==len(rows)//2
    return {"first_presented_n":len(first),"second_presented_n":len(second),
        "first_presented_greedy_correct":sum(x["greedy_correct"] for x in first),
        "second_presented_greedy_correct":sum(x["greedy_correct"] for x in second),
        "first_presented_gold_source_positive":sum(x["gold_source_positive"] for x in first),
        "second_presented_gold_source_positive":sum(x["gold_source_positive"] for x in second),
        "first_presented_gold_copy_vote_positive":sum(x["gold_target_copy_slot_weight"]>0 for x in first),
        "second_presented_gold_copy_vote_positive":sum(x["gold_target_copy_slot_weight"]>0 for x in second)}

def main():
    ap=argparse.ArgumentParser()
    for k in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(k)
    args=ap.parse_args()
    original_bytes=Path(args.receipt).read_bytes()
    data=[json.loads(line) for line in original_bytes.splitlines() if line.strip()]
    assert data and data[0]["stage"]=="input_seal"
    h=data[0]
    assert h["schema"]=="ncq001s55/identity-disjoint-reciprocal/1"
    assert sha(args.checkpoint)==h["model_sha256"]==M
    assert sha(args.tokenizer)==h["tokenizer_sha256"]==T
    assert h["s21_test_opened"] is False and h["source_address_training"] is False
    assert h["production_forward_unchanged"] is True and h["checkpoint_written"] is False
    assert tuple(h["arms"])==ARMS and h["native_steps"]==128
    assert (h["lr_q8"],h["wd_shift"],h["eps"],h["seed"])==(512,20,16,55)
    assert tuple(h["train_articles"])==TRAIN_IDS
    assert tuple(h["heldout_articles"])==STRICT_IDS
    assert h["extra_article"]==EXTRA_ID
    assert (h["train_rows"],h["strict_heldout_rows"],h["extra_rows"],
        h["lexical_heldout_rows"])==(24,24,8,32)
    assert len(h["training_actor_names"])==len(h["strict_heldout_actor_names"])==6
    assert len(h["training_values"])==len(h["strict_heldout_values"])==6
    assert set(h["training_actor_names"]).isdisjoint(h["strict_heldout_actor_names"])
    assert set(h["training_values"]).isdisjoint(h["strict_heldout_values"])
    assert set(TRAIN_IDS).isdisjoint(STRICT_IDS+(EXTRA_ID,))
    assert tuple(h["ordinary_calibration_texts"])==CALIBRATION
    assert tuple(h["original_ordinary_heldout_texts"])==ORDINARY
    assert tuple(h["extra_ordinary_heldout_texts"])==EXTRA_ORDINARY
    assert not (set(CALIBRATION)&set(ORDINARY+EXTRA_ORDINARY))
    assert len(set(ORDINARY+EXTRA_ORDINARY))==16
    seal_context_names={"source_train24":"train_contexts",
        "strict_heldout24":"strict_heldout_contexts",
        "extra_identity8":"extra_identity_contexts",
        "lexical_heldout32":"lexical_heldout_contexts"}
    for panel,n in PANELS_EXPECT.items():
        contexts=h[seal_context_names[panel]]
        assert len(contexts)==n
        assert len({x["prefix_sha256"] for x in contexts})==n
        assert [(c["article"],c["reverse"],c["swap"],c["side"]) for c in contexts]==expected_pairs(panel)
        assert all(len(c["prefix_sha256"])==64 for c in contexts)
        assert all(c["target"]>=0 for c in contexts)
    counts=collections.Counter(x["stage"] for x in data)
    expected_counts={"input_seal":1,"gradient_seal":1,"trained_model":6,
        "readout":6*88,"coarse_margin":6*88,"integrity_gate":1}
    assert counts==expected_counts,(counts,expected_counts)
    grad=next(x for x in data if x["stage"]=="gradient_seal")
    assert grad["source_train_original_copy_loss"]==grad["source_train_original_default_loss"]>0
    assert grad["ordinary_calibration_train_original_loss"]>0
    assert all(grad[k]>0 for k in ("source_wqwk_nonzero","coarse_nonzero",
        "fine_nonzero","ordinary_fine_nonzero"))
    assert (grad["source_gradient_divisor"],grad["ordinary_gradient_divisor"],
        grad["ordinary_fine_mix_divisor"])==(12,4,4)
    assert not grad["source_address_gradient"]
    assert all(len(grad[k])==64 for k in (
        "source_wqwk_sha256","coarse_sha256","fine_sha256","ordinary_fine_sha256"))
    models={x["arm"]:x for x in data if x["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        for prefix in ("source_train24","strict_heldout24","extra_identity8","lexical_heldout32"):
            assert m[prefix+"_total"]==m[prefix+"_coarse"]+m[prefix+"_fine"]>0
        assert all(m[k]>0 for k in (
            "original_ordinary4_heldout_ntp","extended_ordinary16_heldout_ntp",
            "ordinary_calibration_train_ntp"))
        assert m["extended_ordinary16_heldout_ntp"]>=m["original_ordinary4_heldout_ntp"]
        assert m["coarse_param_changed_vs_original"]>=0
        assert m["fine_param_changed_vs_original"]>=0
        assert len(m["wqwk_sha256"])==64
    results={}
    detailed={}
    for item in data:
        if item["stage"] not in ("readout","coarse_margin"):continue
        arm,panel,row_id=item["arm"],item["panel"],item["row_id"]
        assert arm in ARMS and panel in PANELS_EXPECT and 0<=row_id<PANELS_EXPECT[panel]
        k=(arm,panel,row_id)
        expected=expected_pairs(panel)[row_id]
        c=item["source_context"]
        assert (c["article"],c["reverse"],c["swap"],c["side"])==expected
        assert c["prefix_sha256"]==h[seal_context_names[panel]][row_id]["prefix_sha256"]
        assert c["gold_id"]==h[seal_context_names[panel]][row_id]["target"]
        if item["stage"]=="readout":
            check_vote(item)
            assert k not in results
            results[k]=item
        else:
            margin_audit(item)
            assert k not in detailed
            detailed[k]=item
    expected_keys={(arm,panel,i) for arm in ARMS
        for panel,n in PANELS_EXPECT.items() for i in range(n)}
    assert set(results)==set(detailed)==expected_keys
    for k in expected_keys:
        v=results[k];c=detailed[k]
        assert c["source_context"]==v["source_context"]
        assert c["original_full_next_token_loss"]==v["native_full_loss"]
        assert c["original_coarse_loss"]==v["native_coarse_loss"]
        assert c["original_fine_loss"]==v["native_fine_loss"]
        assert c["original_gold_positive"]==v["gold_source_positive"]
        assert c["original_gold_copy_vote_positive"]==(v["gold_target_copy_slot_weight"]>0)
        assert c["original_greedy_correct"]==v["greedy_correct"]
        assert c["selected_coarse_cell"]==v["chosen_coarse"]
        assert c["target_coarse_cell"]==v["target_coarse"]
    for arm in ARMS:
        for panel,n in PANELS_EXPECT.items():
            subset=[results[(arm,panel,i)] for i in range(n)]
            prefix=panel.replace("source_train24","source_train24").replace("strict_heldout24","strict_heldout24")
            prefix=("extra_identity8" if panel=="extra_identity8" else
                    "lexical_heldout32" if panel=="lexical_heldout32" else panel)
            assert sum(x["native_full_loss"] for x in subset)==models[arm][prefix+"_total"]
            assert sum(x["native_coarse_loss"] for x in subset)==models[arm][prefix+"_coarse"]
            assert sum(x["native_fine_loss"] for x in subset)==models[arm][prefix+"_fine"]
    integrity=next(x for x in data if x["stage"]=="integrity_gate")
    assert integrity=={"stage":"integrity_gate","native_arms_completed":6,
        "native_steps_per_arm":128,"original_model_readouts":528,
        "strict_heldout_identity_count":3,
        "original_ordinary_heldout4":4,"ordinary_extended_heldout16":16,
        "train_identity_count":3,"source_address_training":False,"s21_test_opened":False}
    by_panel={arm:{
        panel:recap([results[(arm,panel,i)] for i in range(PANELS_EXPECT[panel])])
        for panel in PANELS_EXPECT} for arm in ARMS}
    positional_posthoc={arm:{panel:posthoc_presentation_position_diagnostic(
        [results[(arm,panel,i)] for i in range(PANELS_EXPECT[panel])])
        for panel in PANELS_EXPECT} for arm in ARMS}
    all_correct_first_presented=all(
        not x["greedy_correct"] or x["queried_side"]==int(x["reverse"])
        for x in results.values())
    episode_panels={arm:{
        panel:check_episodes([results[(arm,panel,i)] for i in range(PANELS_EXPECT[panel])],
            ARTICLES_EXPECT[panel])
        for panel in PANELS_EXPECT} for arm in ARMS}
    classes={arm:{panel:dict(collections.Counter(
        detailed[(arm,panel,i)]["classification"] for i in range(PANELS_EXPECT[panel])))
        for panel in PANELS_EXPECT} for arm in ARMS}
    zero=models["zero"];reverse=models["source_reverse"]
    base=models["source_wqwk"]
    gates={}
    for arm in ("source_coarse","source_coarse_fine","source_coarse_fine_ordinary_quarter"):
        m=models[arm]
        original_recip=episode_panels[arm]["strict_heldout24"]
        lexical_recip=episode_panels[arm]["lexical_heldout32"]
        lex_only=[results[(arm,"lexical_heldout32",i)] for i in range(24)]
        lex_strict=check_episodes(lex_only,STRICT_IDS)
        train=m["source_train24_total"]<zero["source_train24_total"] and m["source_train24_total"]<reverse["source_train24_total"]
        heldout=m["strict_heldout24_total"]<zero["strict_heldout24_total"] and m["strict_heldout24_total"]<reverse["strict_heldout24_total"]
        original=original_recip["fully_reciprocal_greedy_count"]>=3 and original_recip["reciprocal_identity_count"]>=2
        lexical=lex_strict["fully_reciprocal_greedy_count"]>=3 and lex_strict["reciprocal_identity_count"]>=2
        ordinary4=m["original_ordinary4_heldout_ntp"]<=zero["original_ordinary4_heldout_ntp"]
        ordinary16=m["extended_ordinary16_heldout_ntp"]<=zero["extended_ordinary16_heldout_ntp"]
        gain=by_panel[arm]["strict_heldout24"]["greedy_correct"]>by_panel["source_wqwk"]["strict_heldout24"]["greedy_correct"]
        gates[arm]={
            "original_source_training_beats_zero_and_reverse":train,
            "identity_disjoint_heldout_ntp_beats_zero_and_reverse":heldout,
            "three_full_strict_reciprocal_episodes_across_two_identities":original,
            "three_full_lexical_strict_reciprocal_episodes_across_two_identities":lexical,
            "ordinary_original4_nondegradation":ordinary4,
            "ordinary_extended16_nondegradation":ordinary16,
            "heldout_greedy_improvement_vs_source_wqwk":gain,
            "qualified_semantic_context_binding":train and heldout and original and lexical and ordinary4 and ordinary16 and gain,
            "strict_reciprocal_episodes":original_recip["fully_reciprocal_greedy_count"],
            "strict_reciprocal_identities":original_recip["reciprocal_identity_count"],
            "lexical_strict_reciprocal_episodes":lex_strict["fully_reciprocal_greedy_count"],
            "lexical_strict_reciprocal_identities":lex_strict["reciprocal_identity_count"],
            "original4_ordinary_heldout_delta_vs_zero":m["original_ordinary4_heldout_ntp"]-zero["original_ordinary4_heldout_ntp"],
            "extended16_ordinary_heldout_delta_vs_zero":m["extended_ordinary16_heldout_ntp"]-zero["extended_ordinary16_heldout_ntp"],
            "strict_heldout24_ntp_delta_vs_zero":m["strict_heldout24_total"]-zero["strict_heldout24_total"]
        }
        episode_panels[arm]["strict_lexical_only24"]=lex_strict
    out={"schema":"ncq001s55/independent-audit/1",
        "original_receipt_sha256":sha(args.receipt),"record_count":len(data),
        "stage_counts":dict(counts),"original_checkpoint_and_tokenizer_verified":True,
        "s21_test_sealed":True,"original_forward_untouched":True,
        "identity_disjoint_gradient_and_heldout_partitions_verified":True,
        "original_ordinary_heldout_calibration_disjoint":True,
        "all_six_original_native_128step_adamw_arms_complete":True,
        "all_528_original_native_score_loss_greedy_parity_verified":True,
        "all_528_original_integer_64cell_margins_verified":True,
        "native_gradients_original_next_token_only":True,
        "native_gradient_summary":grad,
        "trained_model_original_ntp":models,
        "by_panel":by_panel,"reciprocal_episodes":episode_panels,
        "coarse_failure_classes":classes,
        "posthoc_first_vs_second_presentation_diagnostic":positional_posthoc,
        "posthoc_all_original_correct_outputs_first_presented":all_correct_first_presented,
        "posthoc_presentation_analysis_not_preregistered":True,
        "preregistered_qualification_gates":gates,
        "any_fully_qualified_semantic_learning":any(x["qualified_semantic_context_binding"] for x in gates.values()),
        "new_checkpoint_or_serving_rule_promoted":False,
        "auditor_does_not_rederive_native_butterfly_backward":True,
        "extra_factor_ablations_present_not_predeclared_in_s55":True
    }
    Path(args.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in ("by_panel","coarse_failure_classes","reciprocal_episodes")},indent=2,sort_keys=True))
if __name__=="__main__":main()
