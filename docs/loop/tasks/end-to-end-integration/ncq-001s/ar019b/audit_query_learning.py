#!/usr/bin/env python3
"""Independent AR-019f original native query-gradient and readout audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","common_readout","second_only_readout","contrast_residual_readout")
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
    data=[json.loads(x) for x in Path(args.receipt).read_text().splitlines() if x.strip()]
    assert data and data[0]["stage"]=="input_seal"
    h=data[0]
    assert h["schema"]=="ncq019f/query-conditioned-learning/1"
    assert sha(args.checkpoint)==h["model_sha256"]==M
    assert sha(args.tokenizer)==h["tokenizer_sha256"]==T
    assert h["s21_test_opened"] is False and h["source_address_training"] is False
    assert h["production_forward_unchanged"] is True and h["checkpoint_written"] is False
    assert tuple(h["arms"])==ARMS and h["native_steps"]==128
    assert (h["lr_q8"],h["wd_shift"],h["eps"],h["seed"])==(512,20,16,19019)
    assert tuple(h["train_articles"])==TRAIN_IDS
    assert tuple(h["heldout_articles"])==STRICT_IDS and h["extra_article"]==EXTRA_ID
    assert (h["train_rows"],h["strict_heldout_rows"],h["extra_rows"],
            h["lexical_heldout_rows"])==(24,24,8,32)
    assert (h["first_presented_train_rows"],h["second_presented_train_rows"])==(12,12)
    assert len(h["training_actor_names"])==len(h["strict_heldout_actor_names"])==6
    assert len(h["training_values"])==len(h["strict_heldout_values"])==6
    assert set(h["training_actor_names"]).isdisjoint(h["strict_heldout_actor_names"])
    assert set(h["training_values"]).isdisjoint(h["strict_heldout_values"])
    assert tuple(h["ordinary_calibration_texts"])==CALIBRATION
    assert tuple(h["original_ordinary_heldout_texts"])==ORDINARY
    assert tuple(h["extra_ordinary_heldout_texts"])==EXTRA_ORDINARY
    assert set(CALIBRATION).isdisjoint(ORDINARY+EXTRA_ORDINARY)
    seal_context_names={"source_train24":"train_contexts",
        "strict_heldout24":"strict_heldout_contexts",
        "extra_identity8":"extra_identity_contexts",
        "lexical_heldout32":"lexical_heldout_contexts"}
    for panel,n in PANELS_EXPECT.items():
        c=h[seal_context_names[panel]]
        assert len(c)==n
        assert len({x["prefix_sha256"] for x in c})==n
        assert [(x["article"],x["reverse"],x["swap"],x["side"]) for x in c]==expected_pairs(panel)
    counts=collections.Counter(x["stage"] for x in data)
    assert counts=={"input_seal":1,"gradient_seal":1,"contrast_source_seal":1,"trained_model":4,
        "readout":352,"coarse_margin":352,"integrity_gate":1},counts
    grad=next(x for x in data if x["stage"]=="gradient_seal")
    contrast=next(x for x in data if x["stage"]=="contrast_source_seal")
    assert contrast["contrast_only_from_ordinary_next_token_gradient"] is True
    assert contrast["contrast_second_coordinate_mismatch"]>0
    assert len(contrast["contrast_sha256"])==len(contrast["second_sha256"])==64
    assert grad["source_train24_original_loss"]==(
        grad["first_subset12_original_loss"]+grad["second_subset12_original_loss"])
    assert grad["ordinary_calibration_original_loss"]>0
    assert (grad["source_divisor"],grad["subset_divisor"],
        grad["balanced_halving_divisor"])==(12,6,2)
    assert all(grad[k]>0 for k in ("original_source_wqwk_nonzero",
        "first_source_nonzero","second_source_nonzero","balanced_source_nonzero",
        "coarse_nonzero","fine_nonzero","ordinary_fine_nonzero"))
    assert all(len(grad[k])==64 for k in (
        "original_source_sha256","first_source_sha256","second_source_sha256",
        "balanced_source_sha256","coarse_sha256","fine_sha256",
        "ordinary_fine_sha256"))
    assert not grad["source_address_gradient"]
    nf=int(grad["first_squared_norm"]);ns=int(grad["second_squared_norm"])
    cross=int(grad["cross_dot"]);nb=int(grad["balanced_squared_norm"])
    assert nf>0 and ns>0 and nb>0
    assert abs(cross)**2<=nf*ns
    import math
    assert math.isclose(float(grad["cross_cosine"]),cross/math.sqrt(nf*ns),abs_tol=1e-12)
    assert math.isclose(float(grad["balanced_norm_ratio"]),
        math.sqrt(nb)/(math.sqrt(nf)+math.sqrt(ns)),abs_tol=1e-12)
    assert grad["balanced_historical_rounding_mismatch_count"]>=0
    pairs=grad["paired_first_second_original_gradients"]
    assert len(pairs)==12 and [x["index"] for x in pairs]==list(range(12))
    assert [(x["article"],x["reverse"],x["swap"]) for x in pairs]==[
        (article,reverse,swap) for article in TRAIN_IDS
        for reverse in (False,True) for swap in (False,True)]
    assert sum(x["first_loss"] for x in pairs)==grad["first_subset12_original_loss"]
    assert sum(x["second_loss"] for x in pairs)==grad["second_subset12_original_loss"]
    for row in pairs:
        assert all(len(row[k])==64 for k in ("first_sha256","second_sha256"))
        assert int(row["first_squared_norm"])>0
        assert int(row["second_squared_norm"])>0
        assert abs(int(row["paired_dot"]))**2<=int(row["first_squared_norm"])*int(row["second_squared_norm"])
    models={x["arm"]:x for x in data if x["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        for panel in PANELS_EXPECT:
            assert m[panel+"_total"]==m[panel+"_coarse"]+m[panel+"_fine"]>0
        assert m["extended_ordinary16_heldout_ntp"]>=m["original_ordinary4_heldout_ntp"]>0
        assert m["ordinary_calibration_train_ntp"]>0
        assert len(m["wqwk_sha256"])==64
    readouts={}
    margins={}
    for item in data:
        if item["stage"] not in ("readout","coarse_margin"):continue
        arm,panel,row_id=item["arm"],item["panel"],item["row_id"]
        assert arm in ARMS and panel in PANELS_EXPECT and 0<=row_id<PANELS_EXPECT[panel]
        key=(arm,panel,row_id)
        c=item["source_context"]
        assert (c["article"],c["reverse"],c["swap"],c["side"])==expected_pairs(panel)[row_id]
        assert c["prefix_sha256"]==h[seal_context_names[panel]][row_id]["prefix_sha256"]
        assert c["gold_id"]==h[seal_context_names[panel]][row_id]["target"]
        if item["stage"]=="readout":
            check_vote(item)
            assert key not in readouts
            readouts[key]=item
        else:
            margin_audit(item)
            assert key not in margins
            margins[key]=item
    expected={(arm,panel,i) for arm in ARMS for panel,n in PANELS_EXPECT.items() for i in range(n)}
    assert set(readouts)==set(margins)==expected
    for key in expected:
        a=readouts[key];c=margins[key]
        assert c["source_context"]==a["source_context"]
        assert c["original_full_next_token_loss"]==a["native_full_loss"]
        assert c["original_coarse_loss"]==a["native_coarse_loss"]
        assert c["original_fine_loss"]==a["native_fine_loss"]
        assert c["original_gold_positive"]==a["gold_source_positive"]
        assert c["original_gold_copy_vote_positive"]==(a["gold_target_copy_slot_weight"]>0)
        assert c["original_greedy_correct"]==a["greedy_correct"]
        assert c["selected_coarse_cell"]==a["chosen_coarse"]
        assert c["target_coarse_cell"]==a["target_coarse"]
    for arm in ARMS:
        for panel,n in PANELS_EXPECT.items():
            rows=[readouts[(arm,panel,i)] for i in range(n)]
            for key,field in (("native_full_loss","total"),("native_coarse_loss","coarse"),
                              ("native_fine_loss","fine")):
                assert sum(x[key] for x in rows)==models[arm][panel+"_"+field]
    integrity=next(x for x in data if x["stage"]=="integrity_gate")
    assert integrity=={"stage":"integrity_gate","native_arms_completed":4,
        "native_steps_per_arm":128,"original_model_readouts":352,
        "strict_heldout_identity_count":3,"train_identity_count":3,
        "original_ordinary_heldout4":4,"ordinary_extended_heldout16":16,
        "query_pair_gradient_count":12,"source_address_training":False,"s21_test_opened":False}
    by_panel={arm:{panel:recap([readouts[(arm,panel,i)] for i in range(n)])
        for panel,n in PANELS_EXPECT.items()} for arm in ARMS}
    reciprocal={arm:{panel:check_episodes(
        [readouts[(arm,panel,i)] for i in range(n)],ARTICLES_EXPECT[panel])
        for panel,n in PANELS_EXPECT.items()} for arm in ARMS}
    position={arm:{panel:posthoc_presentation_position_diagnostic(
        [readouts[(arm,panel,i)] for i in range(n)])
        for panel,n in PANELS_EXPECT.items()} for arm in ARMS}
    classification={arm:{panel:dict(collections.Counter(
        margins[(arm,panel,i)]["classification"] for i in range(n)))
        for panel,n in PANELS_EXPECT.items()} for arm in ARMS}
    zero=models["zero"];reverse=zero;balance=models["common_readout"]
    gates={}
    for arm in ("common_readout","second_only_readout","contrast_residual_readout"):
        m=models[arm]
        strict=position[arm]["strict_heldout24"]
        balanced=position["common_readout"]["strict_heldout24"]
        lexrows=[readouts[(arm,"lexical_heldout32",i)] for i in range(24)]
        lexrec=check_episodes(lexrows,STRICT_IDS)
        gr=reciprocal[arm]["strict_heldout24"]
        second=strict["second_presented_greedy_correct"]>=1
        true_source=(strict["second_presented_gold_source_positive"]>
            balanced["second_presented_gold_source_positive"] and
            strict["second_presented_gold_copy_vote_positive"]>
            balanced["second_presented_gold_copy_vote_positive"] and
            strict["first_presented_gold_source_positive"]>=8)
        recipro=(gr["fully_reciprocal_greedy_count"]>=3 and gr["reciprocal_identity_count"]>=2)
        lexical=(lexrec["fully_reciprocal_greedy_count"]>=3 and lexrec["reciprocal_identity_count"]>=2)
        ordinary=(m["original_ordinary4_heldout_ntp"]<=zero["original_ordinary4_heldout_ntp"]
            and m["extended_ordinary16_heldout_ntp"]<=zero["extended_ordinary16_heldout_ntp"])
        domain=(m["strict_heldout24_total"]<=balance["strict_heldout24_total"]
            and m["lexical_heldout32_total"]<=balance["lexical_heldout32_total"])
        train=(m["source_train24_total"]<zero["source_train24_total"]
            and m["source_train24_total"]<reverse["source_train24_total"])
        gates[arm]={
            "second_presented_strict_actual_greedy_success":second,
            "source_query_conditioning_improves_over_balanced":true_source,
            "three_full_reciprocal_strict_episodes_across_two_identities":recipro,
            "three_full_lexical_reciprocal_episodes_across_two_identities":lexical,
            "original4_and_extended16_ordinary_nondegradation":ordinary,
            "strict_heldout_and_lexical_ntp_nondegradation_vs_balanced":domain,
            "source_train_loss_below_zero":train,
            "fully_qualified_semantic_learning":second and true_source and recipro and lexical and ordinary and domain and train,
            "strict_second_presented_correct_count":strict["second_presented_greedy_correct"],
            "strict_second_presented_source_positive_count":strict["second_presented_gold_source_positive"],
            "strict_first_presented_source_positive_count":strict["first_presented_gold_source_positive"],
            "strict_reciprocal_episodes":gr["fully_reciprocal_greedy_count"],
            "strict_lexical_reciprocal_episodes":lexrec["fully_reciprocal_greedy_count"],
            "ordinary_original4_delta_vs_zero":m["original_ordinary4_heldout_ntp"]-zero["original_ordinary4_heldout_ntp"],
            "ordinary_extended16_delta_vs_zero":m["extended_ordinary16_heldout_ntp"]-zero["extended_ordinary16_heldout_ntp"]
        }
        reciprocal[arm]["strict_lexical_only24"]=lexrec
    out={"schema":"ncq019f/independent-audit/1",
        "original_receipt_sha256":sha(args.receipt),"record_count":len(data),"stage_counts":dict(counts),
        "original_checkpoint_and_tokenizer_hashes_verified":True,
        "sealed_S21_TEST":True,
        "identity_disjoint_source_training_verified":True,
        "all_four_128step_native_adamw_arms_complete":True,
        "original_352_native_integer_step_parity_verified":True,
        "original_352_all64_coarse_integer_mixture_parity_verified":True,
        "first_and_second_gradients_independent_score_audit":True,
        "native_gradient_summary":grad,"contrast_seal":contrast,"trained_model_original_ntp":models,
        "by_panel":by_panel,"reciprocal":reciprocal,
        "presentation_position_per_panel":position,
        "coarse_error_classification":classification,
        "predeclared_semantic_gates":gates,
        "any_fully_qualified_semantic_learning":any(v["fully_qualified_semantic_learning"] for v in gates.values()),
        "new_model_promoted":False,
        "auditor_does_not_independently_rederive_original_butterfly_backward":True,
        "extra_inherited_vote_factor_counterfactuals_are_not_serving":True}
    Path(args.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in (
        "by_panel","reciprocal","presentation_position_per_panel","coarse_error_classification")},indent=2,sort_keys=True))
if __name__=="__main__":main()
