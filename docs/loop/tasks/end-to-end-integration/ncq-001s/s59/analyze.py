#!/usr/bin/env python3
"""Independent S59 original native physical source key norm and writer order audit and prespecified gate audit.
Read-only: no native model execution, no source-target training and no S21 TEST."""
import argparse, collections, hashlib, json
from pathlib import Path

M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","balanced_source","second_source","second_plus_readout_ordinary")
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



import math,struct
def hash_i32(q):return hashlib.sha256(b"".join(struct.pack("<i",n) for n in q)).hexdigest()
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def check_path(p):
    assert p["stage"]=="query_path"
    c=p["source_context"]
    ids=p["actor_bpe"]
    assert len(ids)>=2 and p["actor_start"]>=c["source_end"]
    assert p["actor_end_exclusive"]==p["actor_start"]+len(ids)
    assert p["actor_end_exclusive"]<=c["prefix_len"]
    assert len(p["actor_suffix_q64"])==len(p["prediction_q64"])==64
    assert p["actor_suffix_q64"]==p["actor_query_trace"][-1]["query64"]
    assert p["prediction_q_sha256"]==hash_i32(p["prediction_q64"])
    assert int(p["prediction_q_squared_norm"])==dot(p["prediction_q64"],p["prediction_q64"])
    for i,r in enumerate(p["actor_query_trace"]):
        assert r["actor_bpe_id"]==ids[i]
        assert r["query_position"]==p["actor_start"]+i
        assert len(r["query64"])==64
        assert r["query64_sha256"]==hash_i32(r["query64"])
        assert int(r["query64_squared_norm"])==dot(r["query64"],r["query64"])
    assert len(p["source_passage_sha256"])==64
    assert isinstance(p["source_gold_margin"],int)
    assert isinstance(p["gold_source_positive"],bool)
def check_pair(pair,paths):
    a,b=paths
    assert (a["source_context"]["article"],a["source_context"]["reverse"],a["source_context"]["swap"])==(
        b["source_context"]["article"],b["source_context"]["reverse"],b["source_context"]["swap"])
    assert (a["source_context"]["side"],b["source_context"]["side"])==(0,1)
    assert a["source_passage_sha256"]==b["source_passage_sha256"]
    assert a["actor_bpe"]!=b["actor_bpe"]
    assert a["actor_bpe"][-1]==b["actor_bpe"][-1]
    assert pair["stage"]=="query_pair"
    assert pair["same_source_passage"] and pair["different_actor_bpe"]
    assert pair["shared_last_actor_bpe"]
    assert (pair["article"],pair["reverse"],pair["swap"])==(
        a["source_context"]["article"],a["source_context"]["reverse"],a["source_context"]["swap"])
    assert pair["actor0_bpe"]==a["actor_bpe"] and pair["actor1_bpe"]==b["actor_bpe"]
    assert pair["q0_sha256"]==a["prediction_q_sha256"]
    assert pair["q1_sha256"]==b["prediction_q_sha256"]
    ar=a["actor_suffix_q64"];br=b["actor_suffix_q64"]
    aq=a["prediction_q64"];bq=b["prediction_q64"]
    assert pair["after_shared_suffix_q_different_coords"]==sum(x!=y for x,y in zip(ar,br))
    assert int(pair["after_shared_suffix_q_l1"])==sum(abs(x-y) for x,y in zip(ar,br))
    assert pair["prediction_q_different_coords"]==sum(x!=y for x,y in zip(aq,bq))
    assert int(pair["prediction_q_l1"])==sum(abs(x-y) for x,y in zip(aq,bq))
    aa=dot(aq,aq);bb=dot(bq,bq);ab=dot(aq,bq)
    assert int(pair["prediction_q_dot"])==ab
    assert int(pair["prediction_q0_norm2"])==aa
    assert int(pair["prediction_q1_norm2"])==bb
    if aa*bb>0:
        assert math.isclose(pair["prediction_q_cosine"],ab/math.sqrt(aa*bb),abs_tol=1e-12)
    else:assert pair["prediction_q_cosine"] is None
    assert pair["actor0_gold_source_margin"]==a["source_gold_margin"]
    assert pair["actor1_gold_source_margin"]==b["source_gold_margin"]
    assert pair["original_source_score_sign_flip"]==(
        (a["source_gold_margin"]>0)!=(b["source_gold_margin"]>0))
    assert pair["actor0_gold_source_positive"]==a["gold_source_positive"]
    assert pair["actor1_gold_source_positive"]==b["gold_source_positive"]

def kv_score_py(q,key):
    assert len(q)==len(key)==64
    acc=sum(int(a)*int(b) for a,b in zip(q,key))
    return max(-2**31,min(2**31-1,(acc+(1<<17))>>18))
def verify_physical(x,path,readout):
    assert x["stage"]=="physical_source"
    assert x["exact_physical_native_kv_score"] is True
    assert x["source_context"]==path["source_context"]==readout["source_context"]
    assert x["first_entry"]!=x["second_entry"]
    assert x["first_writer_step"]<x["second_writer_step"]
    assert len(x["first_key64"])==len(x["second_key64"])==64
    assert x["first_key_sha256"]==hash_i32(x["first_key64"])
    assert x["second_key_sha256"]==hash_i32(x["second_key64"])
    assert x["query_final_sha256"]==path["prediction_q_sha256"]
    q=path["prediction_q64"]
    f=kv_score_py(q,x["first_key64"]);s=kv_score_py(q,x["second_key64"])
    assert (f,s)==(x["first_score"],x["second_score"])
    assert x["first_minus_second_score"]==f-s
    assert x["physical_first_strict_winner"]==(f>s)
    assert x["physical_second_strict_winner"]==(s>f)
    assert x["physical_source_score_tie"]==(s==f)
    assert x["first_source_rank"]>=1 and x["second_source_rank"]>=1
    assert x["first_sparse_weight"]>=0 and x["second_sparse_weight"]>=0
    assert x["source_election_gold_positive"]==path["gold_source_positive"]
    assert x["source_election_gold_minus_other"]==readout["gold_minus_rival_source_score"]
def verify_physical_pair(pair,a,b,pa,pb):
    assert pair["first_key_identical_between_queries"] is True
    assert pair["second_key_identical_between_queries"] is True
    assert pair["physical_source_order_unchanged"] is True
    assert a["first_key64"]==b["first_key64"]
    assert a["second_key64"]==b["second_key64"]
    assert (a["first_entry"],a["second_entry"])==(b["first_entry"],b["second_entry"])
    assert (a["first_writer_step"],a["second_writer_step"])==(
        b["first_writer_step"],b["second_writer_step"])
    assert (a["first_source_token"],a["second_source_token"])==(
        b["first_source_token"],b["second_source_token"])
    assert (pair["first_entry"],pair["second_entry"])==(a["first_entry"],a["second_entry"])
    assert (pair["first_writer_step"],pair["second_writer_step"])==(
        a["first_writer_step"],a["second_writer_step"])
    assert (pair["first_token"],pair["second_token"])==(
        a["first_source_token"],a["second_source_token"])
    assert pair["first_key_sha256"]==a["first_key_sha256"]
    assert pair["second_key_sha256"]==a["second_key_sha256"]
    assert (pair["actor0_first_score"],pair["actor0_second_score"])==(
        a["first_score"],a["second_score"])
    assert (pair["actor1_first_score"],pair["actor1_second_score"])==(
        b["first_score"],b["second_score"])
    m0=a["first_minus_second_score"];m1=b["first_minus_second_score"]
    assert pair["actor0_physical_first_minus_second"]==m0
    assert pair["actor1_physical_first_minus_second"]==m1
    assert pair["query_swap_physical_margin_delta"]==m1-m0
    assert pair["physical_source_winner_switch"]==((m0>0 and m1<0) or (m0<0 and m1>0))
    assert pair["first_source_winner_actor0"]==(m0>0)
    assert pair["first_source_winner_actor1"]==(m1>0)
    assert pair["second_source_winner_actor0"]==(m0<0)
    assert pair["second_source_winner_actor1"]==(m1<0)
    assert pair["actor0_first_sparse_weight"]==a["first_sparse_weight"]
    assert pair["actor0_second_sparse_weight"]==a["second_sparse_weight"]
    assert pair["actor1_first_sparse_weight"]==b["first_sparse_weight"]
    assert pair["actor1_second_sparse_weight"]==b["second_sparse_weight"]
    mid=[int((x+y)/2) for x,y in zip(pa["prediction_q64"],pb["prediction_q64"])]
    # Python int(x/2) on bounded i64 is exact? floats lose precision at large values,
    # but the two query Q coordinates are clamped i32, sum < 2^33 and safe here.
    assert pair["query_midpoint64"]==mid
    mf=kv_score_py(mid,a["first_key64"]);ms=kv_score_py(mid,a["second_key64"])
    assert (pair["midpoint_first_score"],pair["midpoint_second_score"])==(mf,ms)
    assert pair["midpoint_first_minus_second"]==mf-ms
    delta_raw=sum((y-x)*(k0-k1) for x,y,k0,k1 in zip(
        pa["prediction_q64"],pb["prediction_q64"],
        a["first_key64"],a["second_key64"]))
    assert int(pair["raw_query_difference_dot_key_difference"])==delta_raw


def verify_physical_s59(x,path,readout):
    verify_physical(x,path,readout)
    q=path["prediction_q64"];k0=x["first_key64"];k1=x["second_key64"]
    n0=dot(k0,k0);n1=dot(k1,k1);nq=dot(q,q)
    d0=dot(q,k0);d1=dot(q,k1)
    assert int(x["first_key_norm2"])==n0
    assert int(x["second_key_norm2"])==n1
    assert int(x["q_norm2"])==nq
    assert int(x["first_raw_query_key_dot"])==d0
    assert int(x["second_raw_query_key_dot"])==d1
    assert x["first_key_norm_greater"]==(n0>n1)
    assert x["second_key_norm_greater"]==(n1>n0)
    assert x["counterfactual_not_original_serving"] is True
    valid=nq>0 and n0>0 and n1>0
    assert x["key_norm_nonzero"]==valid
    if valid:
        first=d0/math.sqrt(n0*nq);second=d1/math.sqrt(n1*nq)
        kcos=dot(k0,k1)/math.sqrt(n0*n1)
        assert math.isclose(x["first_query_key_cosine"],first,abs_tol=1e-12)
        assert math.isclose(x["second_query_key_cosine"],second,abs_tol=1e-12)
        assert math.isclose(x["key_cosine"],kcos,abs_tol=1e-12)
        assert x["equal_norm_angular_first_preferred"]==(d0/math.sqrt(n0)>d1/math.sqrt(n1))
    else:
        assert x["first_query_key_cosine"] is None
        assert x["second_query_key_cosine"] is None
        assert x["equal_norm_angular_first_preferred"] is None

def verify_reorder_s59(rec,normal,reverse,qn,qr):
    assert rec["stage"]=="reorder_pair"
    c=qn["source_context"];cr=qr["source_context"]
    assert (c["article"],c["side"],c["swap"])==(
        cr["article"],cr["side"],cr["swap"])
    assert not c["reverse"] and cr["reverse"]
    assert (rec["article"],rec["queried_side"],rec["swap"])==(
        c["article"],c["side"],c["swap"])
    assert rec["normal_reverse"] is False and rec["reordered_reverse"] is True
    assert rec["same_actor_value_tokens_across_reversal"] is True
    assert rec["passage_context_changes"] is True
    assert rec["both_query_and_key_contexts_change_under_reordering"] is True
    assert qn["source_passage_sha256"]!=qr["source_passage_sha256"]
    assert rec["normal_source_passage_sha256"]==qn["source_passage_sha256"]
    assert rec["reverse_source_passage_sha256"]==qr["source_passage_sha256"]
    assert normal["first_source_token"]==reverse["second_source_token"]
    assert normal["second_source_token"]==reverse["first_source_token"]
    assert rec["side0_value_token"]==normal["first_source_token"]
    assert rec["side1_value_token"]==normal["second_source_token"]
    assert rec["side0_normal_writer_step"]==normal["first_writer_step"]
    assert rec["side0_reverse_writer_step"]==reverse["second_writer_step"]
    assert rec["side1_normal_writer_step"]==normal["second_writer_step"]
    assert rec["side1_reverse_writer_step"]==reverse["first_writer_step"]
    n0=dot(normal["first_key64"],normal["first_key64"])
    r0=dot(reverse["second_key64"],reverse["second_key64"])
    n1=dot(normal["second_key64"],normal["second_key64"])
    r1=dot(reverse["first_key64"],reverse["first_key64"])
    assert [int(rec[k]) for k in ("side0_norm2_normal","side0_norm2_reverse",
        "side1_norm2_normal","side1_norm2_reverse")]==[n0,r0,n1,r1]
    assert rec["side0_key_norm_changes_with_order"]==(n0!=r0)
    assert rec["side1_key_norm_changes_with_order"]==(n1!=r1)
    assert (rec["side0_score_normal"],rec["side0_score_reverse"])==(
        normal["first_score"],reverse["second_score"])
    assert (rec["side1_score_normal"],rec["side1_score_reverse"])==(
        normal["second_score"],reverse["first_score"])
    assert rec["original_order_physical_first_margin"]==normal["first_minus_second_score"]
    assert rec["reversed_order_physical_first_margin"]==reverse["first_minus_second_score"]

def analyze_key_norm_panel(rows,readouts):
    assert len(rows)==len(readouts)
    normfirst=sum(x["first_key_norm_greater"] for x in rows)
    normsecond=sum(x["second_key_norm_greater"] for x in rows)
    first_original=sum(x["physical_first_strict_winner"] for x in rows)
    angular_first=sum(x["equal_norm_angular_first_preferred"] is True for x in rows)
    angular_second=sum(x["equal_norm_angular_first_preferred"] is False for x in rows)
    angle_opposes_native=sum(x["physical_first_strict_winner"] and
        x["first_query_key_cosine"]<x["second_query_key_cosine"]
        for x in rows if x["key_norm_nonzero"])
    norm_bias_reversed=sum(x["first_key_norm_greater"] and
        x["equal_norm_angular_first_preferred"] is False for x in rows)
    first=[x for x in rows if x["source_context"]["side"]==int(x["source_context"]["reverse"])]
    second=[x for x in rows if x["source_context"]["side"]!=int(x["source_context"]["reverse"])]
    assert len(first)==len(second)==len(rows)//2
    return {"n":len(rows),"first_key_norm_larger":normfirst,
        "second_key_norm_larger":normsecond,
        "key_norms_equal":len(rows)-normfirst-normsecond,
        "physical_first_key_strict_wins":first_original,
        "equal_norm_angular_first_wins":angular_first,
        "equal_norm_angular_second_wins":angular_second,
        "zero_key_norm_count":sum(not x["key_norm_nonzero"] for x in rows),
        "physical_first_wins_but_angular_second_favored":angle_opposes_native,
        "first_key_norm_larger_but_angular_second_favored":norm_bias_reversed,
        "physical_first_wins_on_second_fact_queries":sum(x["physical_first_strict_winner"] for x in second),
        "angular_second_favored_on_second_fact_queries":sum(
            x["equal_norm_angular_first_preferred"] is False for x in second),
        "physical_second_wins_on_second_fact_queries":sum(x["physical_second_strict_winner"] for x in second)}

def main():
    ap=argparse.ArgumentParser()
    for k in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(k)
    args=ap.parse_args()
    raw=[json.loads(x) for x in Path(args.receipt).read_text().splitlines() if x.strip()]
    assert raw and raw[0]["stage"]=="input_seal"
    h=raw[0]
    assert h["schema"]=="ncq001s59/keynorm-writer-position/1"
    assert sha(args.checkpoint)==h["model_sha256"]==M
    assert sha(args.tokenizer)==h["tokenizer_sha256"]==T
    assert not h["s21_test_opened"] and not h["source_address_training"]
    assert h["production_forward_unchanged"] and not h["checkpoint_written"]
    assert tuple(h["arms"])==ARMS and h["native_steps"]==128
    assert (h["lr_q8"],h["wd_shift"],h["eps"],h["seed"])==(512,20,16,59)
    assert tuple(h["train_articles"])==TRAIN_IDS
    assert tuple(h["heldout_articles"])==STRICT_IDS and h["extra_article"]==EXTRA_ID
    assert (h["train_rows"],h["strict_heldout_rows"],h["extra_rows"],
        h["lexical_heldout_rows"])==(24,24,8,32)
    assert len(h["training_actor_names"])==len(h["strict_heldout_actor_names"])==6
    assert set(h["training_actor_names"]).isdisjoint(h["strict_heldout_actor_names"])
    assert tuple(h["ordinary_calibration_texts"])==CALIBRATION
    assert tuple(h["original_ordinary_heldout_texts"])==ORDINARY
    assert tuple(h["extra_ordinary_heldout_texts"])==EXTRA_ORDINARY
    assert set(CALIBRATION).isdisjoint(ORDINARY+EXTRA_ORDINARY)
    seal_names={"source_train24":"train_contexts",
        "strict_heldout24":"strict_heldout_contexts",
        "extra_identity8":"extra_identity_contexts",
        "lexical_heldout32":"lexical_heldout_contexts"}
    for panel,n in PANELS_EXPECT.items():
        v=h[seal_names[panel]]
        assert len(v)==n
        assert [(x["article"],x["reverse"],x["swap"],x["side"]) for x in v]==expected_pairs(panel)
        assert len({x["prefix_sha256"] for x in v})==n
    count=collections.Counter(x["stage"] for x in raw)
    assert count=={"input_seal":1,"gradient_seal":1,"trained_model":4,
        "readout":352,"coarse_margin":352,"query_path":352,"query_pair":176,
         "physical_source":352,"reorder_pair":176,"integrity_gate":1},count
    g=next(x for x in raw if x["stage"]=="gradient_seal")
    assert g["source_train24_original_loss"]==(
        g["first_subset12_original_loss"]+g["second_subset12_original_loss"])>0
    assert g["ordinary_calibration_original_loss"]>0
    assert (g["subset_divisor"],g["balanced_halving_divisor"],2)==(6,2,2)
    assert all(g[k]>0 for k in (
        "first_source_nonzero","second_source_nonzero","balanced_source_nonzero",
        "coarse_nonzero","fine_nonzero","ordinary_fine_nonzero"))
    assert all(len(g[k])==64 for k in (
        "first_source_sha256","second_source_sha256","balanced_source_sha256",
        "coarse_sha256","fine_sha256","ordinary_fine_sha256"))
    assert not g["source_address_gradient"]
    nf=int(g["first_squared_norm"]);ns=int(g["second_squared_norm"])
    dot1=int(g["cross_dot"]);nc=int(g["balanced_squared_norm"]);nd=nc
    assert min(nf,ns,nc,nd)>0 and abs(dot1)**2<=nf*ns
    assert math.isclose(g["cross_cosine"],dot1/math.sqrt(nf*ns),abs_tol=1e-12)
    assert len(g["paired_first_second_original_gradients"])==12
    assert sum(x["first_loss"] for x in g["paired_first_second_original_gradients"])==g["first_subset12_original_loss"]
    assert sum(x["second_loss"] for x in g["paired_first_second_original_gradients"])==g["second_subset12_original_loss"]
    models={x["arm"]:x for x in raw if x["stage"]=="trained_model"}
    assert set(models)==set(ARMS)
    for arm,m in models.items():
        assert m["steps"]==128
        for panel in PANELS_EXPECT:
            assert m[panel+"_total"]==m[panel+"_coarse"]+m[panel+"_fine"]>0
        assert m["extended_ordinary16_heldout_ntp"]>=m["original_ordinary4_heldout_ntp"]>0
        assert m["ordinary_calibration_train_ntp"]>0 and len(m["wqwk_sha256"])==64
    readout={};margin={};path={};pair={};physical={};reorder={}
    for x in raw:
        stage=x["stage"]
        if stage not in ("readout","coarse_margin","query_path","query_pair","physical_source","reorder_pair"):continue
        arm,panel=x["arm"],x["panel"]
        assert arm in ARMS and panel in PANELS_EXPECT
        if stage=="query_pair":
            n=PANELS_EXPECT[panel]//2;i=x["pair_id"]
            assert 0<=i<n
            key=(arm,panel,i);assert key not in pair
            pair[key]=x
            continue
        if stage=="reorder_pair":
            n=PANELS_EXPECT[panel]//2;i=x["pair_id"]
            assert 0<=i<n
            key=(arm,panel,i);assert key not in reorder
            reorder[key]=x
            continue
        i=x["row_id"]
        assert 0<=i<PANELS_EXPECT[panel]
        key=(arm,panel,i)
        c=x["source_context"]
        assert (c["article"],c["reverse"],c["swap"],c["side"])==expected_pairs(panel)[i]
        assert c["prefix_sha256"]==h[seal_names[panel]][i]["prefix_sha256"]
        assert c["gold_id"]==h[seal_names[panel]][i]["target"]
        if stage=="readout":
            check_vote(x);assert key not in readout;readout[key]=x
        elif stage=="coarse_margin":
            margin_audit(x);assert key not in margin;margin[key]=x
        elif stage=="query_path":
            check_path(x);assert key not in path;path[key]=x
        else:
            assert key not in physical
            physical[key]=x
    expected={(a,p,i) for a in ARMS for p,n in PANELS_EXPECT.items() for i in range(n)}
    expected_pair={(a,p,i) for a in ARMS for p,n in PANELS_EXPECT.items() for i in range(n//2)}
    assert set(readout)==set(margin)==set(path)==set(physical)==expected
    assert set(pair)==set(reorder)==expected_pair
    for key in expected:
        r=readout[key];c=margin[key];q=path[key]
        assert c["original_full_next_token_loss"]==r["native_full_loss"]
        assert c["original_coarse_loss"]==r["native_coarse_loss"]
        assert c["original_fine_loss"]==r["native_fine_loss"]
        assert c["source_context"]==r["source_context"]==q["source_context"]
        assert c["original_gold_positive"]==r["gold_source_positive"]==q["gold_source_positive"]
        assert q["source_gold_margin"]==r["gold_minus_rival_source_score"]
        verify_physical_s59(physical[key],q,r)
        assert c["original_greedy_correct"]==r["greedy_correct"]
        assert c["selected_coarse_cell"]==r["chosen_coarse"]
    for key in expected_pair:
        a,p,i=key
        check_pair(pair[key],(path[(a,p,2*i)],path[(a,p,2*i+1)]))
        verify_physical_pair(pair[key],
            physical[(a,p,2*i)],physical[(a,p,2*i+1)],
            path[(a,p,2*i)],path[(a,p,2*i+1)])
        normal_index=(i//4)*8+i%4
        reverse_index=normal_index+4
        verify_reorder_s59(reorder[key],physical[(a,p,normal_index)],
            physical[(a,p,reverse_index)],path[(a,p,normal_index)],
            path[(a,p,reverse_index)])
    for arm in ARMS:
        for panel,n in PANELS_EXPECT.items():
            rows=[readout[(arm,panel,i)] for i in range(n)]
            for k,l in (("native_full_loss","total"),("native_coarse_loss","coarse"),
                        ("native_fine_loss","fine")):
                assert sum(x[k] for x in rows)==models[arm][panel+"_"+l]
    integrity=next(x for x in raw if x["stage"]=="integrity_gate")
    assert integrity=={"stage":"integrity_gate","native_arms_completed":4,
        "native_steps_per_arm":128,"original_model_readouts":352,
        "strict_heldout_identity_count":3,"train_identity_count":3,
        "original_ordinary_heldout4":4,"ordinary_extended_heldout16":16,
        "query_pair_gradient_count":12,"query_path_rows":352,"query_pair_rows":176,
         "physical_source_rows":352,"reorder_pair_rows":176,
        "source_address_training":False,"s21_test_opened":False}
    panels={a:{p:recap([readout[(a,p,i)] for i in range(n)])
        for p,n in PANELS_EXPECT.items()} for a in ARMS}
    episodes={a:{p:check_episodes([readout[(a,p,i)] for i in range(n)],ARTICLES_EXPECT[p])
        for p,n in PANELS_EXPECT.items()} for a in ARMS}
    position={a:{p:posthoc_presentation_position_diagnostic(
        [readout[(a,p,i)] for i in range(n)])
        for p,n in PANELS_EXPECT.items()} for a in ARMS}
    query={a:{p:{
        "pair_count":PANELS_EXPECT[p]//2,
        "different_q_after_shared_actor_suffix":sum(
            pair[(a,p,i)]["after_shared_suffix_q_different_coords"]>0
            for i in range(PANELS_EXPECT[p]//2)),
        "different_prediction_q":sum(pair[(a,p,i)]["prediction_q_different_coords"]>0
            for i in range(PANELS_EXPECT[p]//2)),
        "query_source_score_margin_flips":sum(pair[(a,p,i)]["original_source_score_sign_flip"]
            for i in range(PANELS_EXPECT[p]//2)),
        "median_prediction_q_l1":sorted(int(pair[(a,p,i)]["prediction_q_l1"])
            for i in range(PANELS_EXPECT[p]//2))[PANELS_EXPECT[p]//4],
        "query_cosines":[pair[(a,p,i)]["prediction_q_cosine"]
            for i in range(PANELS_EXPECT[p]//2)]
    } for p in PANELS_EXPECT} for a in ARMS}
    zero=models["zero"];balance=models["balanced_source"]
    gates={}
    for arm in ("second_source","second_plus_readout_ordinary"):
        m=models[arm]
        pos=position[arm]["strict_heldout24"]
        strict=episodes[arm]["strict_heldout24"]
        lex=check_episodes([readout[(arm,"lexical_heldout32",i)] for i in range(24)],STRICT_IDS)
        second=pos["second_presented_greedy_correct"]>=1
        reciprocal=(strict["fully_reciprocal_greedy_count"]>=3 and strict["reciprocal_identity_count"]>=2)
        lexical=(lex["fully_reciprocal_greedy_count"]>=3 and lex["reciprocal_identity_count"]>=2)
        ordinary=(m["original_ordinary4_heldout_ntp"]<=zero["original_ordinary4_heldout_ntp"]
             and m["extended_ordinary16_heldout_ntp"]<=zero["extended_ordinary16_heldout_ntp"])
        domain=(m["source_train24_total"]<zero["source_train24_total"]
            and m["strict_heldout24_total"]<=balance["strict_heldout24_total"]
            and m["lexical_heldout32_total"]<=balance["lexical_heldout32_total"])
        gates[arm]={
            "native_real_second_fact_heldout_greedy_gate":second,
            "strict_three_reciprocal_episodes_two_identities":reciprocal,
            "lexical_three_reciprocal_episodes_two_identities":lexical,
            "original4_and_extended16_ordinary_nondegradation":ordinary,
            "trained_contextual_domain_loss_gate":domain,
            "full_semantic_qualification":second and reciprocal and lexical and ordinary and domain,
            "strict_second_greedy_correct":pos["second_presented_greedy_correct"],
            "strict_first_greedy_correct":pos["first_presented_greedy_correct"],
            "strict_second_gold_source_positive":pos["second_presented_gold_source_positive"],
            "original4_ordinary_delta_vs_zero":m["original_ordinary4_heldout_ntp"]-zero["original_ordinary4_heldout_ntp"],
            "extended16_ordinary_delta_vs_zero":m["extended_ordinary16_heldout_ntp"]-zero["extended_ordinary16_heldout_ntp"]}
        episodes[arm]["strict_lexical_only24"]=lex
    physical_stats={a:{p:{
        "pairs":PANELS_EXPECT[p]//2,
        "physical_winner_switches":sum(pair[(a,p,i)]["physical_source_winner_switch"]
            for i in range(PANELS_EXPECT[p]//2)),
        "physical_first_wins_actor0":sum(pair[(a,p,i)]["first_source_winner_actor0"]
            for i in range(PANELS_EXPECT[p]//2)),
        "physical_first_wins_actor1":sum(pair[(a,p,i)]["first_source_winner_actor1"]
            for i in range(PANELS_EXPECT[p]//2)),
        "physical_second_wins_actor0":sum(pair[(a,p,i)]["second_source_winner_actor0"]
            for i in range(PANELS_EXPECT[p]//2)),
        "physical_second_wins_actor1":sum(pair[(a,p,i)]["second_source_winner_actor1"]
            for i in range(PANELS_EXPECT[p]//2)),
        "nonzero_physical_query_delta":sum(pair[(a,p,i)]["query_swap_physical_margin_delta"]!=0
            for i in range(PANELS_EXPECT[p]//2)),
        "median_signed_physical_margin_delta":sorted(pair[(a,p,i)]["query_swap_physical_margin_delta"]
            for i in range(PANELS_EXPECT[p]//2))[PANELS_EXPECT[p]//4],
        "physical_midpoint_first_wins":sum(pair[(a,p,i)]["midpoint_first_minus_second"]>0
            for i in range(PANELS_EXPECT[p]//2))
    } for p in PANELS_EXPECT} for a in ARMS}
    angular_stats={a:{panel:analyze_key_norm_panel(
        [physical[(a,panel,i)] for i in range(n)],
        [readout[(a,panel,i)] for i in range(n)])
        for panel,n in PANELS_EXPECT.items()} for a in ARMS}
    reorder_stats={a:{panel:{
        "matched_reorder_pairs":PANELS_EXPECT[panel]//2,
        "side0_value_key_norm_changes":sum(reorder[(a,panel,i)]["side0_key_norm_changes_with_order"]
            for i in range(PANELS_EXPECT[panel]//2)),
        "side1_value_key_norm_changes":sum(reorder[(a,panel,i)]["side1_key_norm_changes_with_order"]
            for i in range(PANELS_EXPECT[panel]//2)),
        "same_side0_value_token_across_reversal_count":PANELS_EXPECT[panel]//2,
        "same_side1_value_token_across_reversal_count":PANELS_EXPECT[panel]//2
    } for panel in PANELS_EXPECT} for a in ARMS}
    out={"schema":"ncq001s59/independent-audit/1",
        "receipt_sha256":sha(args.receipt),"record_count":len(raw),"stages":dict(count),
        "original_checkpoint_and_tokenizer_sha_verified":True,"s21_test_sealed":True,
        "all_four_128step_native_original_adamw_arms":True,
        "all_352_real_original_native_readout_and_margin_parity":True,
        "all_352_original_actor_BPE_query_traces_verified":True,
        "all_176_query_actor_swap_pairs_integer_Q_and_physical_keys_verified":True,
        "original_native_full_backward_not_independently_derived":True,
        "source_gradient":g,"trained_model":models,
        "per_panel_original_readout":panels,"per_panel_episodes":episodes,
        "per_panel_first_second_source_and_greedy":position,
        "query_actor_path_comparisons":query,
        "fixed_physical_source_key_comparisons":physical_stats,
        "key_norm_and_angular_diagnostic":angular_stats,
        "native_observed_source_reorder_diagnostic":reorder_stats,
        "all_352_key_norm_raw_dot_cosine_diagnostics_verified":True,
        "all_176_original_value_token_matched_reorder_pairs_verified":True,
        "equal_norm_angular_counterfactual_never_used_for_serving":True,
        "source_reorder_confounds_key_and_query_contexts":True,
        "qualification_gates":gates,
         "any_full_semantic_qualification":any(x["full_semantic_qualification"] for x in gates.values()),
        "model_promoted":False,"extra_copy_factor_scores_never_used_in_training":True}
    Path(args.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in (
        "per_panel_original_readout","per_panel_episodes","per_panel_first_second_source_and_greedy")},indent=2,sort_keys=True))
if __name__=="__main__":main()
