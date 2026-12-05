#!/usr/bin/env python3
"""Independent AR024d saved-only native gradient/source-direction auditor.
Verifies original NTP gradient SHAs and exact signed-integer pair arithmetic;
does NOT independently reimplement original Butterfly forward/backprop/AdamW.
"""
import collections,hashlib,json,math,sys
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
CURRENT="cfd253a19f52c463018ecec2e42e678ee985fbcfae880ba47582bc8aee0f2fde"
PRIOR="11629229ca4e92d427fdbb270042f3652f2cf2455dd0e780eceb7bd72d2c08b2"
MODES=["original","read_only","copy_only","combined"]
ARMS=["zero","original","read_only","copy_only","combined"]
def sha(b):return hashlib.sha256(b).hexdigest()
def hash_vec(v):return sha(b"".join(int(x).to_bytes(8,"little",signed=True) for x in v))
def inner(a,b):
    assert len(a)==len(b)
    return (sum(x*y for x,y in zip(a,b)),sum(x*x for x in a),sum(y*y for y in b))
def cosine(dot,aa,bb):return dot/(math.sqrt(aa)*math.sqrt(bb)) if aa and bb else 0.
def bkey(v):return v["article"],v["reverse"],v["swap"],v["side"]
def pairkey(v):return v["article"],v["reverse"],v["swap"]
def score(q,k):
    assert len(q)==len(k)==64
    return max(-(1<<31),min((1<<31)-1,(sum(x*y for x,y in zip(q,k))+(1<<17))>>18))
def main():
    raw=Path(sys.argv[1]).read_bytes();priorb=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes();tok=Path(sys.argv[4]).read_bytes()
    output=Path(sys.argv[5])
    assert sha(raw)==CURRENT and sha(priorb)==PRIOR
    assert sha(model)==M and sha(tok)==T
    rows=[json.loads(s) for s in raw.splitlines()]
    old=[json.loads(s) for s in priorb.splitlines()]
    assert collections.Counter(x["stage"] for x in rows)=={
        "seal":1,"gradient":96,"pair_gradient":48,"summary":1}
    seal=rows[0]
    assert seal["schema"]=="ar024d/native-surrogate-actor-gradient-direction/1"
    assert seal["model_sha256"]==M and seal["tokenizer_sha256"]==T
    assert seal["modes"]==MODES and seal["train_articles"]==[0,2,3]
    assert seal["cases"]==24 and seal["matched_pairs"]==12
    assert seal["no_heldout_gradients"] and seal["no_optimizer_updates"]
    assert seal["original_next_BPE_mask_only"] and seal["S21_TEST_unopened"]
    previous={(x["arm"],bkey(x)):x for x in old if x["stage"]=="train_gradient"}
    assert len(previous)==96
    gradients={(x["mode"],bkey(x)):x for x in rows if x["stage"]=="gradient"}
    expectedkeys={(a,rev,sw,side) for a in [0,2,3] for rev in (False,True) for sw in (False,True) for side in (0,1)}
    assert set(gradients)=={(m,k) for m in MODES for k in expectedkeys}
    assert len(gradients)==96
    states={}
    for (mode,k),x in gradients.items():
        v=x["vector"]
        assert len(v)==22528
        assert hash_vec(v)==x["vector_sha256"]
        assert x["nonzero_count"]==sum(t!=0 for t in v)
        assert x["original_forward_loss"] is True
        y=previous[(mode,k)]
        assert x["target"]==y["target"] and x["loss"]==y["loss"]
        assert x["vector_sha256"]==y["source_grad_sha256"]
        states[mode,k]=v
    metrics=[]
    for p in [x for x in rows if x["stage"]=="pair_gradient"]:
        mode=p["mode"];k=pairkey(p)
        assert (mode,k) not in {(r["mode"],pairkey(r)) for r in metrics}
        assert mode in MODES
        v0=states[mode,k+(0,)];v1=states[mode,k+(1,)]
        dot,a2,b2=inner(v0,v1)
        diff=[a-b for a,b in zip(v0,v1)]
        contrast2=sum(x*x for x in diff)
        common2=sum(((x+y)//2 if x+y>=0 else -((-(x+y))//2))**2 for x,y in zip(v0,v1))
        # Native truncates integer signed division toward zero, not Python floor.
        assert (p["dot"],p["norm0_sq"],p["norm1_sq"])==(str(dot),str(a2),str(b2))
        assert math.isclose(p["cosine"],cosine(dot,a2,b2),abs_tol=1e-12)
        assert p["difference_nonzero_coordinates"]==sum(x!=0 for x in diff)
        assert p["difference_sha256"]==hash_vec(diff)
        assert p["difference_squared_norm"]==str(contrast2)
        assert p["common_squared_norm"]==str(common2)
        assert p["actor_antisymmetric_nonzero"]==(any(x!=0 for x in diff))
        metrics.append(p)
    assert len(metrics)==48
    history={mode:[p for p in metrics if p["mode"]==mode] for mode in MODES}
    assert all(len(v)==12 for v in history.values())
    for item in rows[-1]["mode_stats"]:
        arr=history[item["mode"]]
        assert item["paired_cases"]==12
        assert item["actor_antisymmetric_pairs"]==sum(x["actor_antisymmetric_nonzero"] for x in arr)
    assert rows[-1]["native_gradient_rows"]==96
    assert rows[-1]["pair_records"]==48 and rows[-1]["original_model_sha256_unchanged"]
    assert rows[-1]["no_model_promoted"] and rows[-1]["S21_TEST_unopened"]
    # Paired heldout queries and original fixed physical keys are inherited
    # verbatim from the PREVIOUS real native AR024c execution, not regenerated.
    oldreads={(x["arm"],bkey(x)):x for x in old if x["stage"]=="readout"}
    oldpairs={(x["arm"],pairkey(x)):x for x in old if x["stage"]=="pair"}
    assert len(oldreads)==120 and len(oldpairs)==60
    comparisons={}
    for arm in ARMS:
        p=[x for (a,k),x in oldpairs.items() if a==arm]
        assert len(p)==12
        correctly_selected=0;correct_second=0;correct_both=0
        for x in p:
            k=pairkey(x)
            q0=oldreads[(arm,k+(0,))]
            q1=oldreads[(arm,k+(1,))]
            assert q0["physical_actor0_k64"]==q1["physical_actor0_k64"]
            assert q0["physical_actor1_k64"]==q1["physical_actor1_k64"]
            assert x["physical_fixed_actor0_k64"]==q0["physical_actor0_k64"]
            assert x["physical_fixed_actor1_k64"]==q0["physical_actor1_k64"]
            s00=score(q0["q64"],q0["physical_actor0_k64"])
            s01=score(q0["q64"],q0["physical_actor1_k64"])
            s10=score(q1["q64"],q1["physical_actor0_k64"])
            s11=score(q1["q64"],q1["physical_actor1_k64"])
            m0=s00-s01;m1=s10-s11
            assert m0==q0["physical_margin_actor0_minus_actor1"]==x["actor0_query_margin"]
            assert m1==q1["physical_margin_actor0_minus_actor1"]==x["actor1_query_margin"]
            correct=m0>0 and m1<0
            both=q0["correct"] and q1["correct"]
            second=q0["correct"] if k[1] else q1["correct"]
            assert x["source_reciprocal"]==correct
            assert x["generated_reciprocal"]==both
            assert x["second_presented_correct"]==second
            correctly_selected+=correct;correct_both+=both;correct_second+=second
        strict=[x for (a,k),x in oldreads.items() if a==arm]
        ordinary=[x for x in old if x["stage"]=="ordinary" and x["arm"]==arm]
        assert len(ordinary)==4
        o4=sum(x["loss"] for x in ordinary)
        total=sum(x["original_native_masked_next_BPE_loss"] for x in strict)
        correct=sum(x["correct"] for x in strict)
        oldsum=next(x for x in old if x["stage"]=="arm_summary" and x["arm"]==arm)
        assert (correct,total,correctly_selected,correct_both,correct_second,o4)==(
           oldsum["strict_correct"],oldsum["strict_loss"],oldsum["physical_reciprocal"],
           oldsum["generated_reciprocal"],oldsum["second_presented_correct"],oldsum["ordinary4_loss"])
        comparisons[arm]={"strict_correct":correct,"strict_NTP":total,
            "reciprocal_physical":correctly_selected,
            "reciprocal_generated":correct_both,
            "second_presented_correct":correct_second,"ordinary4_NTP":o4}
    oldzero={pairkey(x):x for (a,k),x in oldpairs.items() if a=="zero"}
    better={}
    for arm in ARMS:
        rec=[x for (a,k),x in oldpairs.items() if a==arm]
        better[arm]=sum(x["actor0_query_margin"]-x["actor1_query_margin"]>
                         oldzero[pairkey(x)]["actor0_query_margin"]-
                         oldzero[pairkey(x)]["actor1_query_margin"] for x in rec)
    assert better["combined"]==8
    assert comparisons["combined"]["reciprocal_physical"]==0
    assert comparisons["combined"]["second_presented_correct"]==0
    assert comparisons["combined"]["ordinary4_NTP"]>comparisons["zero"]["ordinary4_NTP"]
    antisym={m:sum(x["actor_antisymmetric_nonzero"] for x in history[m]) for m in MODES}
    assert antisym=={"original":7,"read_only":12,"copy_only":12,"combined":12}
    gates={
      "combined_antisym_nontrivial_eight_or_more":antisym["combined"]>=8,
      "combined_margin_separation_improved_eight_or_more":better["combined"]>=8,
      "combined_physical_reciprocal_two_or_more":comparisons["combined"]["reciprocal_physical"]>=2,
      "combined_second_generated_BPE_at_least_one":comparisons["combined"]["second_presented_correct"]>=1,
      "combined_ordinary4_nondegradation":comparisons["combined"]["ordinary4_NTP"]<=comparisons["zero"]["ordinary4_NTP"],
    }
    extra={}
    for mode in MODES:
        p=history[mode]
        ratios=[]
        for x in p:
            c=int(x["common_squared_norm"])
            d=int(x["difference_squared_norm"])
            ratios.append(d/c if c else None)
        extra[mode]={"paired_gradient_antisymmetric":antisym[mode],
            "mean_pair_cosine":sum(x["cosine"] for x in p)/len(p),
            "per_pair_difference_common_ratio":ratios,
            "mean_difference_common_ratio":sum(x for x in ratios if x is not None)/len([x for x in ratios if x is not None]) if any(x is not None for x in ratios) else None}
    # Post-result exploratory diagnosis; not a preregistered qualification condition.
    crossmode={}
    for mode in ("copy_only","read_only","original"):
        cosines=[];ratios=[]
        for (m,k),vector in states.items():
            if m!="combined":continue
            other=states[mode,k]
            dot,a2,b2=inner(vector,other)
            if a2 and b2:cosines.append(cosine(dot,a2,b2))
            if a2:ratios.append(math.sqrt(b2/a2))
        crossmode[mode]={"n_nonzero_cosines":len(cosines),
            "mean_combined_cosine":sum(cosines)/len(cosines) if cosines else None,
            "minimum_combined_cosine":min(cosines) if cosines else None,
            "mean_component_norm_relative_to_combined":sum(ratios)/len(ratios) if ratios else None}
    result={"schema":"ar024d/saved-only-paired-query-gradient-direction-audit/1",
        "posthoc_combined_crossmode_gradient_alignment":crossmode,
        "gradient_native_receipt_sha256":CURRENT,
        "prior_strict_original_native_receipt_sha256":PRIOR,
        "model_sha256":M,"tokenizer_sha256":T,
        "native_gradient_vectors":96,"native_pair_gradient_rows":48,
        "all_96_signed_22528D_gradient_vectors_rehashed":True,
        "all_48_exact_integer_vector_diff_dot_norm_recomputed":True,
        "full_original_BPTT_or_AdamW_independently_implemented":False,
        "source_fixed_score_5_arms_12_pairs_recomputed_from_original_QK":True,
        "all_60_physical_pair_elections_recomputed":True,
        "gradient_query_antisym":antisym,
        "heldout_margin_improved_vs_zero":better,
        "heldout_native_metrics":[{"arm":arm,**comparisons[arm]} for arm in ARMS],
        "preregistered_combined_gates":gates,
        "combined_qualified":all(gates.values()),
        "posthoc_gradient_direction_statistics":extra,
        "no_model_promoted":True,
        "S21_TEST_unopened":True}
    output.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k!="posthoc_gradient_direction_statistics"},indent=2,sort_keys=True))
if __name__=="__main__":main()
