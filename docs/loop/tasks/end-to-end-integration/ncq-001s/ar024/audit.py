#!/usr/bin/env python3
"""Independent saved-only exact Q15 physical source-score + next-BPE gradient audit.
Does not independently implement native Butterfly forward/BPTT or native AdamW.
"""
import sys,json,hashlib,collections,math
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=["zero","source_common","source_contrast","source_reverse_contrast","readout_only","source_plus_readout"]
TRAIN=[0,2,3]
STRICT=[1,4,5]
VALUES=["arrow","balloon","barrel","baseball","beach","bicycle","bookshelf","branch",
    "bridge","bucket","cabinet","castle","chair","cloth"]
ACTORS=["Adela","Annika","Aurelia","Cordelia","Callahan","Fintan","Avalon","Halcyon",
    "Bastian","Cillian","Celina","Evelina","Delphine","Emmeline"]
ORDINARY=["The river flowed beneath the ancient bridge","Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor","Bright stars appeared above the mountain ridge"]
def sha(blob):return hashlib.sha256(blob).hexdigest()
def pack_i64(vec):return b"".join(int(x).to_bytes(8,"little",signed=True) for x in vec)
def hash_i64(vec):return sha(pack_i64(vec))
def trunc_div(x,d):return x//d if x>=0 else -((-x)//d)
def signed_cos(a,b):
    assert len(a)==len(b)
    dot=sum(x*y for x,y in zip(a,b))
    aa=sum(x*x for x in a)
    bb=sum(y*y for y in b)
    cosine=dot/math.sqrt(aa*bb) if aa and bb else 0.0
    return (str(dot),str(aa),str(bb),cosine)
def kv_score(q,k):
    assert len(q)==len(k)==64
    dot=sum(a*b for a,b in zip(q,k))
    val=(dot+(1<<17))//(1<<18)
    return max(-(1<<31),min((1<<31)-1,val))
def fixture(article,reverse,swap,side):
    facts=[f"{ACTORS[2*article+i]} carried the {VALUES[2*article+(i^int(swap))]}." for i in (0,1)]
    if reverse:facts.reverse()
    return f"{facts[0]} {facts[1]} What did {ACTORS[2*article+side]} carry?"
def key(r):return (r["article"],r["reverse"],r["swap"],r["side"])
def pkey(r):return (r["article"],r["reverse"],r["swap"])
def report():
    native=Path(sys.argv[1]).read_bytes()
    m=Path(sys.argv[2]).read_bytes()
    tok=Path(sys.argv[3]).read_bytes()
    prior=Path(sys.argv[4]).read_bytes()
    output=Path(sys.argv[5])
    assert sha(m)==MODEL and sha(tok)==TOK
    source=[json.loads(x) for x in prior.splitlines()]
    historic={(r["article"],r["reverse"],r["swap"],r["side"]):r for r in source
              if r["stage"]=="relational" and r["condition"]=="original"}
    assert len(historic)==56
    voc=json.loads(tok)["model"]["vocab"]
    data=[json.loads(l) for l in native.splitlines()]
    count=collections.Counter(x["stage"] for x in data)
    print("STAGES",dict(count))
    assert count=={"seal":1,"train_gradient":24,"pair_gradient":12,"gradient_seal":1,
                   "trained_model":6,"readout":144,"pair":72,"ordinary":24,
                   "arm_summary":6,"summary":1}
    seal=data[0]
    assert seal["stage"]=="seal" and seal["schema"]=="ar024/physical-native-source-gradient-tomography/1"
    assert seal["checkpoint_sha256"]==MODEL and seal["tokenizer_sha256"]==TOK
    assert seal["train_actor_articles"]==TRAIN and seal["strict_actor_articles"]==STRICT
    assert seal["training_cases"]==seal["strict_cases"]==24 and seal["same_passage_pairs"]==12
    assert seal["gradient_normalizer"]==6
    assert seal["arms"]==ARMS and seal["original_AdamW_updates_per_arm"]==1
    assert (seal["lr_q8"],seal["wd_shift"],seal["eps"],seal["seed"])==(512,20,16,24024)
    assert seal["original_model_untouched"] is True and seal["S21_TEST_unopened"] is True
    train=[r for r in data if r["stage"]=="train_gradient"]
    assert len(train)==24 and {key(r) for r in train}=={
         (a,b,c,d) for a in TRAIN for b in (False,True) for c in (False,True) for d in (0,1)}
    actor_sum={0:None,1:None}
    for row in train:
        assert row["loss_from_original_hierarchical_BPTT"] is True
        assert row["no_gold_source_address"] is True and row["original_masked_NTP"]>0
        target=voc.get("Ġ"+VALUES[2*row["article"]+(row["side"]^int(row["swap"]))])
        assert row["source_BPE"]==target
        v=row["source_vector"]
        assert len(v)>0 and hash_i64(v)==row["source_vector_sha256"]
        assert len(row["coarse_gradient_sha256"])==len(row["fine_gradient_sha256"])==64
        a=row["side"]
        if actor_sum[a] is None:actor_sum[a]=[0]*len(v)
        assert len(actor_sum[a])==len(v)
        actor_sum[a]=[x+y for x,y in zip(actor_sum[a],v)]
    normalized={actor:[trunc_div(x,6) for x in actor_sum[actor]] for actor in (0,1)}
    common=[trunc_div(x+y,2) for x,y in zip(normalized[0],normalized[1])]
    contrast=[trunc_div(x-y,2) for x,y in zip(normalized[0],normalized[1])]
    reversed_contrast=[-v for v in contrast]
    gradseal=next(r for r in data if r["stage"]=="gradient_seal")
    assert gradseal["original_actor0_train_loss"]==sum(x["original_masked_NTP"] for x in train if x["side"]==0)
    assert gradseal["original_actor1_train_loss"]==sum(x["original_masked_NTP"] for x in train if x["side"]==1)
    assert gradseal["group0_normalized_source_sha256"]==hash_i64(normalized[0])
    assert gradseal["group1_normalized_source_sha256"]==hash_i64(normalized[1])
    assert gradseal["common_source_sha256"]==hash_i64(common)
    assert gradseal["contrast_source_sha256"]==hash_i64(contrast)
    assert gradseal["reverse_source_sha256"]==hash_i64(reversed_contrast)
    assert gradseal["original_native_masked_BPE_training_only"] is True
    paired=collections.defaultdict(dict)
    for r in train:paired[pkey(r)][r["side"]]=r
    assert len(paired)==12 and all(set(v)=={0,1} for v in paired.values())
    pair_grads=[r for r in data if r["stage"]=="pair_gradient"]
    assert len(pair_grads)==12 and {pkey(r) for r in pair_grads}==set(paired)
    original_grad_cos=[]
    for r in pair_grads:
        both=paired[pkey(r)]
        expected=signed_cos(both[0]["source_vector"],both[1]["source_vector"])
        assert (r["source_dot"],r["source_norm0_sq"],r["source_norm1_sq"])==expected[:3]
        assert math.isclose(r["source_cosine"],expected[3],abs_tol=1e-13)
        assert r["same_physical_passage"] is True
        for prefix in ("coarse","fine"):
            dot=int(r[prefix+"_dot"])
            norm0=int(r[prefix+"_norm0_sq"]);norm1=int(r[prefix+"_norm1_sq"])
            calc=dot/math.sqrt(norm0*norm1) if norm0 and norm1 else 0.0
            assert math.isclose(calc,r[prefix+"_cosine"],abs_tol=1e-13)
        original_grad_cos.append(expected[3])
    assert all(math.isfinite(x) for x in original_grad_cos)
    trained=[r for r in data if r["stage"]=="trained_model"]
    assert [r["arm"] for r in trained]==ARMS
    assert all(r["step"]==1 and r["no_checkpoint_saved_or_promoted"] is True and r["original_frozen_checkpoint_sha256"]==MODEL for r in trained)
    assert all(len(r["checkpoint_sha256"])==len(r["wqwk_parameter_sha256"])==64 for r in trained)
    wqwk={r["arm"]:r["wqwk_parameter_sha256"] for r in trained}
    assert wqwk["readout_only"]==wqwk["zero"]
    assert wqwk["source_common"]==wqwk["source_plus_readout"]
    assert wqwk["source_contrast"]!=wqwk["source_reverse_contrast"]
    readouts=[x for x in data if x["stage"]=="readout"]
    assert len(readouts)==144
    read_by={}
    for r in readouts:
        arm=r["arm"]; k=key(r)
        assert arm in ARMS and r["article"] in STRICT
        assert (arm,k) not in read_by
        historical=historic[k]
        assert r["source_text"]==fixture(*k)
        assert r["prefix_sha256"]==historical["prefix_sha256"]
        assert r["original_next_BPE_target"]==historical["gold_id"]
        assert r["physical_actor0_step"]==historical["fixed_actor0_step"]
        assert r["physical_actor1_step"]==historical["fixed_actor1_step"]
        assert r["correct"]==(r["actual_original_greedy"]==r["original_next_BPE_target"])
        assert r["original_native_masked_next_BPE_loss"]==r["coarse_loss"]+r["fine_loss"]
        assert r["native_prepared_reference_parity_exact"]
        assert r["physical_writer_lag_exact"] and r["true_masked_NTP_equals_probe"]
        assert len(r["q64"])==len(r["physical_actor0_k64"])==len(r["physical_actor1_k64"])==64
        s0=kv_score(r["q64"],r["physical_actor0_k64"])
        s1=kv_score(r["q64"],r["physical_actor1_k64"])
        assert (r["physical_score_actor0"],r["physical_score_actor1"])==(s0,s1)
        assert r["physical_margin_actor0_minus_actor1"]==s0-s1
        read_by[arm,k]=r
    assert len(read_by)==144
    pairs=[r for r in data if r["stage"]=="pair"]
    assert len(pairs)==72
    paired={};byarm={a:[] for a in ARMS}
    for p in pairs:
        arm=p["arm"];k=pkey(p)
        assert (arm,k) not in paired
        r0=read_by[arm,k+(0,)];r1=read_by[arm,k+(1,)]
        assert r0["physical_actor0_k64"]==r1["physical_actor0_k64"]
        assert r0["physical_actor1_k64"]==r1["physical_actor1_k64"]
        assert p["physical_fixed_actor0_k64"]==r0["physical_actor0_k64"]
        assert p["physical_fixed_actor1_k64"]==r0["physical_actor1_k64"]
        assert p["source_key_identity_preserved"] is True
        assert p["actor0_query_margin"]==r0["physical_margin_actor0_minus_actor1"]
        assert p["actor1_query_margin"]==r1["physical_margin_actor0_minus_actor1"]
        assert p["actor_query_margin_separation"]==p["actor0_query_margin"]-p["actor1_query_margin"]
        physical=p["actor0_query_margin"]>0 and p["actor1_query_margin"]<0
        generated=r0["correct"] and r1["correct"]
        second=r0["correct"] if k[1] else r1["correct"]
        assert p["correct_source_reciprocal"]==physical
        assert p["generated_answer_reciprocal"]==generated
        assert p["second_presented_generated_correct"]==second
        assert (p["correct_next_BPE_actor0"],p["correct_next_BPE_actor1"])==(r0["correct"],r1["correct"])
        assert (p["actual_native_greedy_actor0"],p["actual_native_greedy_actor1"])==(r0["actual_original_greedy"],r1["actual_original_greedy"])
        paired[arm,k]=p;byarm[arm].append(p)
    assert all(len(byarm[a])==12 for a in ARMS)
    zero={pkey(p):p for p in byarm["zero"]}
    changed=sum(p["actor_query_margin_separation"]>zero[pkey(p)]["actor_query_margin_separation"] for p in byarm["source_common"])
    reciprocal_physical=sum(p["correct_source_reciprocal"] for p in byarm["source_common"])
    second_success=sum(p["second_presented_generated_correct"] for p in byarm["source_common"])
    reciprocal_generated=sum(p["generated_answer_reciprocal"] for p in byarm["source_common"])
    oldordinary=[x for x in source if x["stage"]=="ordinary"]
    assert len(oldordinary)==4
    oldtargets={i:x["target"] for i,x in enumerate(oldordinary)}
    ordinary=[x for x in data if x["stage"]=="ordinary"]
    assert len(ordinary)==24
    ordinary_stats={}
    for arm in ARMS:
        rs=[x for x in ordinary if x["arm"]==arm]
        assert len(rs)==4 and {x["id"] for x in rs}==set(range(4))
        for r in rs:
            assert r["original_NTP_parity"] and r["target"]==oldtargets[r["id"]]
            assert r["correct"]==(r["greedy"]==r["target"])
            assert r["original_masked_NTP"]==r["coarse_loss"]+r["fine_loss"]
        ordinary_stats[arm]=(sum(r["original_masked_NTP"] for r in rs),sum(r["correct"] for r in rs))
    summaries=[x for x in data if x["stage"]=="arm_summary"]
    assert [x["arm"] for x in summaries]==ARMS
    measured=[]
    for r in summaries:
        arm=r["arm"];rs=[v for (a,k),v in read_by.items() if a==arm]
        ps=byarm[arm];assert len(rs)==24 and len(ps)==12
        info=dict(arm=arm,
            strict_correct=sum(v["correct"] for v in rs),
            strict_loss=sum(v["original_native_masked_next_BPE_loss"] for v in rs),
            correct_second=sum(v["second_presented_generated_correct"] for v in ps),
            physical_reciprocal=sum(v["correct_source_reciprocal"] for v in ps),
            generated_reciprocal=sum(v["generated_answer_reciprocal"] for v in ps),
            ordinary4_loss=ordinary_stats[arm][0],
            ordinary4_correct=ordinary_stats[arm][1],
            actor_separation_sum=sum(v["actor_query_margin_separation"] for v in ps))
        assert r["same_source_keys_under_actor_query"]
        for src,dst in [("native_heldout24_correct_greedy","strict_correct"),
              ("native_heldout24_total_masked_NTP","strict_loss"),
              ("correct_second_presented","correct_second"),
              ("physical_reciprocal_count","physical_reciprocal"),
              ("generated_reciprocal_count","generated_reciprocal"),
              ("ordinary4_NTP","ordinary4_loss"),("ordinary4_correct","ordinary4_correct")]:
            assert r[src]==info[dst]
        assert math.isclose(r["mean_actor_query_physical_margin_separation"],info["actor_separation_sum"]/12,abs_tol=1e-12)
        measured.append(info)
    zero_ordinary=ordinary_stats["zero"][0];common_ordinary=ordinary_stats["source_common"][0]
    diagnostic=changed>=8 and reciprocal_physical>=1 and common_ordinary<=zero_ordinary
    semantic=diagnostic and second_success>=1 and reciprocal_generated>=1
    last=data[-1]
    assert last["stage"]=="summary" and last["recorded_arm_names"]==ARMS
    assert last["real_native_gradient_train_cases"]==24 and last["strict_native_cases_per_arm"]==24
    assert last["strict_reciprocal_pairs_per_arm"]==12
    assert last["source_common_margin_separation_improved_vs_zero_pairs"]==changed
    assert last["source_common_reciprocal_physical_source_pairs"]==reciprocal_physical
    assert last["source_common_second_presented_correct_BPE"]==second_success
    assert last["source_common_reciprocal_generated_pairs"]==reciprocal_generated
    assert last["source_common_ordinary4_NTP"]==common_ordinary
    assert last["matched_zero_ordinary4_NTP"]==zero_ordinary
    assert last["diagnostic_qualification"]==diagnostic
    assert last["semantic_model_qualification"]==semantic
    assert last["model_original_hash_unchanged"] and last["S21_TEST_unopened"] and last["no_model_promoted"]
    assert len(last["arm_results"])==6
    for r,m in zip(last["arm_results"],measured):
        assert r["arm"]==m["arm"]
        assert r["native_heldout24_correct_greedy"]==m["strict_correct"]
        assert r["native_heldout24_total_masked_NTP"]==m["strict_loss"]
    zero_by_article={str(a):sum(not any(v!=0 for v in r["source_vector"]) for r in train if r["article"]==a) for a in TRAIN}
    assert zero_by_article=={"0":8,"2":3,"3":1}
    zero_count=sum(zero_by_article.values())
    assert zero_count==12
    raw_pairs=collections.defaultdict(dict)
    for r in train:raw_pairs[pkey(r)][r["side"]]=r
    assert len(raw_pairs)==12
    both_nonzero_pairs=sum(all(any(v!=0 for v in r["source_vector"]) for r in pair.values()) for pair in raw_pairs.values())
    assert both_nonzero_pairs==5
    output_obj={
      "schema":"ar024/independent-saved-physical-key-and-native-gradient-audit/1",
      "posthoc_source_gradient_zero_count":zero_count,
      "posthoc_source_gradient_zero_by_article":zero_by_article,
      "posthoc_12_source_pairs_with_both_nonzero_gradients":both_nonzero_pairs,
      "native_receipt_sha256":sha(native),"frozen_model_sha256":MODEL,"tokenizer_sha256":TOK,
      "original_AR019e_cross_receipt_contexts_verified":24,
      "native_stage_counts":dict(count),"train_source_gradient_vectors":24,"gradient_dim":len(actor_sum[0]),
      "all_train_source_vectors_rehashed":True,
      "all_12_pair_source_gradient_dots_and_cosines_independently_recomputed":True,
      "all_source_group_normalizers_and_directions_independently_recomputed":True,
      "coarse_fine_gradients_not_independently_reconstructed":True,
      "all_144_original_integer_QK_scores_independently_recomputed":True,
      "all_72_fixed_physical_key_pair_preferences_independently_recomputed":True,
      "all_144_actual_greedy_and_original_NTP_receipts_checked":True,
      "native_forward_or_full_BPTT_independently_reimplemented":False,
      "original_native_AdamW_independently_reimplemented":False,
      "all_24_ordinary_true_NTP_decisions_checked":True,
      "source_key_identity_stable_within_all_pairs":True,
      "group_source_gradient_cosine":signed_cos(normalized[0],normalized[1])[3],
      "same_passage_source_gradient_cosines":original_grad_cos,
      "common_margin_improved_pairs":changed,"common_reciprocal_physical_pairs":reciprocal_physical,
      "common_ordinary4_nondegradation":common_ordinary<=zero_ordinary,
      "diagnostic_qualification":diagnostic,"semantic_model_qualification":semantic,
      "arm_results":measured,"no_checkpoint_promoted":True}
    output.write_text(json.dumps(output_obj,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in output_obj.items() if k!="same_passage_source_gradient_cosines"},indent=2,sort_keys=True))
if __name__=="__main__":report()
