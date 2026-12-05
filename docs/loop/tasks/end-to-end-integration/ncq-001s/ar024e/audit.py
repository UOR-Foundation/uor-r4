#!/usr/bin/env python3
"""Independent original native 2x2 query x target signed gradient arithmetic audit.
Original ButterflyV4 forward/BPTT not independently implemented.
"""
import hashlib,json,sys,collections
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
N="08a3314d7f9b3eecd5d3116740c97602abad62966620492448c3c77f4f7bbcbf"
OLD="cfd253a19f52c463018ecec2e42e678ee985fbcfae880ba47582bc8aee0f2fde"
MODES=["original","read_only","copy_only","combined"]
VALUES=["arrow","balloon","barrel","baseball","beach","bicycle","bookshelf","branch","bridge","bucket","cabinet","castle","chair","cloth"]
def sha(b):return hashlib.sha256(b).hexdigest()
def vec_hash(v):return sha(b"".join(int(x).to_bytes(8,"little",signed=True) for x in v))
def key(x):return x["mode"],x["article"],x["reverse"],x["swap"],x["query_side"],x["target_side"]
def pairkey(x):return x["mode"],x["article"],x["reverse"],x["swap"]
def d(a,b):return [x-y for x,y in zip(a,b)]
def add(a,b):return [x+y for x,y in zip(a,b)]
def n2(a):return sum(x*x for x in a)
def main():
    raw=Path(sys.argv[1]).read_bytes()
    prev=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes()
    tok=Path(sys.argv[4]).read_bytes()
    dest=Path(sys.argv[5])
    assert sha(raw)==N and sha(prev)==OLD and sha(model)==M and sha(tok)==T
    data=[json.loads(x) for x in raw.splitlines()]
    history=[json.loads(x) for x in prev.splitlines()]
    assert collections.Counter(r["stage"] for r in data)=={"seal":1,"cell":192,"factorial":48,"summary":1}
    seal=data[0]
    assert seal["schema"]=="ar024e/native-query-target-2x2-gradient/1"
    assert seal["model_sha256"]==M and seal["tokenizer_sha256"]==T
    assert seal["train_articles"]==[0,2,3] and seal["passages"]==12
    assert seal["factorial_cells_per_passage"]==4 and seal["original_native_gradient_rows"]==192
    assert seal["modes"]==MODES and seal["no_optimizer_steps"]
    assert seal["strict_unopened"] and seal["S21_TEST_unopened"]
    original={(r["mode"],r["article"],r["reverse"],r["swap"],r["side"]):r for r in history if r["stage"]=="gradient"}
    assert len(original)==96
    cells={key(x):x for x in data if x["stage"]=="cell"}
    assert len(cells)==192
    expected={(mode,a,rev,sw,q,y) for mode in MODES for a in (0,2,3)
       for rev in (False,True) for sw in (False,True) for q in (0,1) for y in (0,1)}
    assert set(cells)==expected
    vocab=json.loads(tok)["model"]["vocab"]
    for k,r in cells.items():
        mode,a,rev,sw,q,y=k
        target=vocab["Ġ"+VALUES[2*a+(y^int(sw))]]
        assert r["target"]==target
        assert r["natural_diagonal"]==(q==y)
        assert r["counterfactual_target_is_intentionally_wrong"]==(q!=y)
        assert len(r["gradient"])==22528
        assert r["gradient_sha256"]==vec_hash(r["gradient"])
        assert r["gradient_nonzero"]==sum(v!=0 for v in r["gradient"])
        assert r["original_masked_next_BPE_loss"]>0
        if q==y:
            prevrow=original[(mode,a,rev,sw,q)]
            assert (r["target"],r["original_masked_next_BPE_loss"],r["gradient_sha256"])==(
                prevrow["target"],prevrow["loss"],prevrow["vector_sha256"])
    table={}
    for r in (r for r in data if r["stage"]=="factorial"):
        mode,a,rev,sw=pairkey(r)
        assert (mode,a,rev,sw) not in table
        vs=[cells[(mode,a,rev,sw,q,y)]["gradient"] for q,y in [(0,0),(0,1),(1,0),(1,1)]]
        g00,g01,g10,g11=vs
        query=add(d(g10,g00),d(g11,g01))
        target=add(d(g01,g00),d(g11,g10))
        interaction=d(d(g11,g10),d(g01,g00))
        assert r["labels"]==[cells[(mode,a,rev,sw,0,0)]["target"],cells[(mode,a,rev,sw,0,1)]["target"]]
        assert r["losses"]==[cells[(mode,a,rev,sw,q,y)]["original_masked_next_BPE_loss"] for q,y in [(0,0),(0,1),(1,0),(1,1)]]
        assert r["query_effect_twice_sha256"]==vec_hash(query)
        assert r["target_effect_twice_sha256"]==vec_hash(target)
        assert r["interaction_sha256"]==vec_hash(interaction)
        assert r["query_effect_twice_norm_sq"]==str(n2(query))
        assert r["target_effect_twice_norm_sq"]==str(n2(target))
        assert r["interaction_norm_sq"]==str(n2(interaction))
        assert r["query_effect_nonzero_count"]==sum(x!=0 for x in query)
        assert r["query_dominates_target"]==(n2(query)>n2(target))
        table[mode,a,rev,sw]=r
    assert len(table)==48
    aggregates=[]
    for mode in MODES:
        rs=[x for (m,*_),x in table.items() if m==mode]
        assert len(rs)==12
        aggregates.append({"mode":mode,"query_effect_nonzero_pairs":sum(r["query_effect_nonzero_count"]>0 for r in rs),
            "query_dominates_target_pairs":sum(r["query_dominates_target"] for r in rs),"pairs":12})
    assert data[-1]["stage"]=="summary" and data[-1]["mode_results"]==aggregates
    assert data[-1]["frozen_model_unchanged"] and data[-1]["strict_not_evaluated"] and data[-1]["S21_TEST_unopened"] and data[-1]["no_model_promoted"]
    decision={r["mode"]:r for r in aggregates}
    import math
    query_direction_cosines=[]
    query_copy_norm_ratios=[]
    for a in (0,2,3):
        for rev in (False,True):
            for sw in (False,True):
                def query_effect(mode):
                    g00=cells[(mode,a,rev,sw,0,0)]["gradient"]
                    g01=cells[(mode,a,rev,sw,0,1)]["gradient"]
                    g10=cells[(mode,a,rev,sw,1,0)]["gradient"]
                    g11=cells[(mode,a,rev,sw,1,1)]["gradient"]
                    return add(d(g10,g00),d(g11,g01))
                combined=query_effect("combined")
                copy=query_effect("copy_only")
                dot=sum(x*y for x,y in zip(combined,copy))
                normc=n2(combined)
                normp=n2(copy)
                cosine=dot/(math.sqrt(normc)*math.sqrt(normp)) if normc and normp else None
                query_direction_cosines.append(cosine)
                query_copy_norm_ratios.append(math.sqrt(normp/normc) if normc else None)
    divergence=sum(v is not None and v<0.95 for v in query_direction_cosines)
    assert divergence==0
    all_predeclared={
        "combined_query_effect_nonzero_eight_or_more":decision["combined"]["query_effect_nonzero_pairs"]>=8,
        "combined_query_dominates_target_eight_or_more":decision["combined"]["query_dominates_target_pairs"]>=8,
        "combined_query_direction_differs_from_copy_cosine_under_0_95_eight_or_more":divergence>=8,
    }
    result={
       "schema":"ar024e/independent-factorial-query-target-gradient-audit/1",
       "preregistered_gates":all_predeclared,
       "preregistered_full_diagnostic_pass":all(all_predeclared.values()),
       "combined_vs_copy_query_cosines_12":query_direction_cosines,
       "combined_vs_copy_query_divergent_under_0_95_count":divergence,
       "combined_vs_copy_query_mean_cosine":sum(v for v in query_direction_cosines if v is not None)/len([v for v in query_direction_cosines if v is not None]),
       "combined_vs_copy_query_mean_copy_norm_ratio":sum(v for v in query_copy_norm_ratios if v is not None)/len([v for v in query_copy_norm_ratios if v is not None]),
       "original_native_receipt_sha256":N,"ar024d_original_native_receipt_sha256":OLD,
       "original_checkpoint_sha256":M,"tokenizer_sha256":T,
       "all_192_signed_22528D_native_gradients_independently_rehashed":True,
       "all_96_natural_diagonal_gradients_match_original_native_AR024d":True,
       "all_48_factorial_query_target_interaction_integer_vectors_reconstructed":True,
       "original_ButterflyV4_BPTT_independently_reimplemented":False,
       "actual_model_optimizer_updates":0,
       "query_effect_nonzero_pairs":{m:r["query_effect_nonzero_pairs"] for m,r in decision.items()},
       "query_effect_dominates_target_pairs":{m:r["query_dominates_target_pairs"] for m,r in decision.items()},
       "basic_combined_diagnostic_partial":decision["combined"]["query_dominates_target_pairs"]>=8 and decision["combined"]["query_effect_nonzero_pairs"]>=8,
       "combined_vs_copy_query_direction_divergence_independently_measured":True,
       "semantic_model_qualification":False,"no_model_promoted":True,"S21_TEST_unopened":True}
    dest.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
    print(json.dumps(result,sort_keys=True,indent=2))
if __name__=="__main__":main()
