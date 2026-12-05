#!/usr/bin/env python3
"""AR025 frozen S2 stereographic/metrology, synthetic packing, and source gates.
Offline numpy/scipy allowed: no changes to original native serving or optimizer.
"""
import json,gzip,hashlib,math,sys
from pathlib import Path
import numpy as np
from scipy.spatial.distance import cdist,pdist,squareform
from scipy.stats import spearmanr
from scipy.sparse.csgraph import minimum_spanning_tree
RNG=np.random.default_rng(25025)
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
COMP="bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8"
RAW="b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198"
INPUT="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b6ff0b65f27b8fb6ad054a"
# Correct AR019j receipt hash is checked below without a target BPE leak.
AR019J="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
def sha(b):return hashlib.sha256(b).hexdigest()
def norm(v):
    z=np.linalg.norm(v,axis=-1,keepdims=True)
    return v/np.where(z==0,1,z),np.squeeze(z,axis=-1)
def chart(x):
    return x[:,:2]/(1-x[:,2:3])
def inv_chart(c):
    r2=np.sum(c*c,axis=-1,keepdims=True)
    return np.concatenate([2*c/(1+r2),(r2-1)/(1+r2)],axis=1)
def rank_neighbors(d,k):
    o=np.argsort(d,axis=1,kind="stable")
    return o[:,1:k+1]
def metrology(x):
    x=np.unique(np.asarray(x,dtype=np.float64),axis=0)
    n=len(x)
    if n<16:return {"n":n,"TwoNN":None,"MST":None,"correlation":None}
    d=squareform(pdist(x))
    np.fill_diagonal(d,np.inf)
    r=np.sort(d,axis=1)[:,:2]
    valid=(r[:,0]>1.e-13)&(r[:,1]>r[:,0])
    twonn=(1/np.mean(np.log(r[valid,1]/r[valid,0]))) if np.sum(valid)>8 else None
    samples=[16,32,64,128,256,512]
    samples=[s for s in samples if s<=n]
    slopes=[]
    for seed in [1818,1819,1820,1821]:
        rg=np.random.default_rng(seed)
        perm=rg.permutation(n)
        vals=[]
        for size in samples:
            ds=squareform(pdist(x[perm[:size]]))
            mst=minimum_spanning_tree(ds)
            vals.append(float(mst.sum()))
        if len(vals)>=3 and min(vals)>0:
            beta=np.polyfit(np.log(samples),np.log(vals),1)[0]
            if 0<beta<.95:slopes.append(1/(1-beta))
    d=squareform(pdist(x))
    tr=d[np.triu_indices(n,1)]
    tr=tr[tr>0]
    qs=np.quantile(tr,[.02,.04,.08,.16,.32])
    fractions=np.array([np.mean(tr<=r) for r in qs])
    correlation=float(np.polyfit(np.log(qs),np.log(fractions),1)[0]) if np.all(np.diff(qs)>0) else None
    return {"n":n,"TwoNN":None if twonn is None else float(twonn),
        "MST":float(np.median(slopes)) if slopes else None,
        "correlation":correlation}
def sierpinski(n):
    vertices=np.array([[0.,0.],[1.,0.],[.5,math.sqrt(3)/2]])
    p=np.zeros(2);out=[]
    for t in range(n+30):
        p=(p+vertices[int(RNG.integers(3))])/2.
        if t>=30:out.append(p.copy())
    return np.array(out)
def apollonian_approx(n):
    # Deterministic finite recursive tangent-circle construction.
    # Three mutually tangent equal interior seed circles, their common
    # Soddy gap, and three further gaps; no infinite gasket claim.
    centers=[complex(0,0),complex(2,0),complex(1,math.sqrt(3))]
    circles=[(c,1.) for c in centers]
    # Descartes positive Soddy solution for three equal curvature circles.
    curvs=[1.,1.,1.]
    b4=sum(curvs)+2*math.sqrt(sum(curvs[i]*curvs[j] for i in range(3) for j in range(i+1,3)))
    z4=(sum(centers)+2*complex(np.sqrt(sum(centers[i]*centers[j] for i in range(3) for j in range(i+1,3)))))/b4
    circles.append((z4,1./b4))
    # Nested children by approximating tangent triples and selecting the
    # positive branch with disjoint interiors. Conservative finite sample.
    edges=[(0,1,3),(1,2,3),(0,2,3)]
    for _ in range(5):
        nextedges=[]
        for ids in edges:
            bs=[1/circles[j][1] for j in ids]
            zs=[circles[j][0] for j in ids]
            k=sum(bs)+2*math.sqrt(max(0,sum(bs[i]*bs[j] for i in range(3) for j in range(i+1,3))))
            root=np.sqrt(sum(bs[i]*bs[j]*zs[i]*zs[j] for i in range(3) for j in range(i+1,3)))
            z=(sum(bs[i]*zs[i] for i in range(3))+2*root)/k
            if k>0 and np.isfinite(z.real) and np.isfinite(z.imag):
                cid=len(circles);circles.append((z,1/k))
                nextedges += [(ids[0],ids[1],cid),(ids[0],ids[2],cid),(ids[1],ids[2],cid)]
        edges=nextedges[:50]
    weights=np.array([max(1e-12,r**2) for _,r in circles]);weights/=weights.sum()
    ids=RNG.choice(len(circles),size=n,p=weights)
    angles=2*math.pi*RNG.random(n)
    points=np.array([[circles[i][0].real+circles[i][1]*math.cos(a),
                      circles[i][0].imag+circles[i][1]*math.sin(a)] for i,a in zip(ids,angles)])
    return points, len(circles)
def write(path,obj):Path(path).write_text(json.dumps(obj,sort_keys=True,indent=2)+"\n")
def chart_population(v,name,basis):
    unit,_=norm(v)
    s,_=norm(unit[:,basis])
    valid=(1-s[:,2])>=.05
    cart=chart(s[valid]);inv=inv_chart(cart)
    reconstructed=np.linalg.norm(inv-s[valid],axis=1)
    ch=np.linalg.norm(s[:,None,:]-s[None,:,:],axis=-1)
    np.fill_diagonal(ch,np.inf)
    ch2=np.linalg.norm(cart[:,None,:]-cart[None,:,:],axis=-1)
    np.fill_diagonal(ch2,np.inf)
    src=ch[np.ix_(valid,valid)]
    src[range(len(cart)),range(len(cart))]=np.inf
    neighbors={}
    for k in (5,10):
        src_n=rank_neighbors(src,k);chart_n=rank_neighbors(ch2,k)
        neighbors[str(k)]=float(np.mean([len(set(a)&set(b))/k for a,b in zip(src_n,chart_n)]))
    ranks=[];ids=list(range(0,len(cart),max(1,len(cart)//100)))[:100]
    for idx in ids:
        sr=np.argsort(np.argsort(src[idx]))
        cr=np.argsort(np.argsort(ch2[idx]))
        val=spearmanr(sr,cr).statistic
        if np.isfinite(val):ranks.append(float(val))
    corr=float(np.mean(ranks)) if ranks else None
    quant=np.round(cart*32768)/32768
    quant_rec=inv_chart(quant)
    return {"name":name,"n":len(v),"basis":basis,"valid":int(np.sum(valid)),
        "excluded_near_pole":int(np.sum(~valid)),"inverse_median_error":float(np.median(reconstructed)),
        "inverse_max_error":float(np.max(reconstructed)),
        "inverse_float64_fraction_under_1e-8":float(np.mean(reconstructed<1e-8)),
        "inverse_Q15_median_error":float(np.median(np.linalg.norm(quant_rec-s[valid],axis=1))),
        "spherical_topk_neighbors_preserved":neighbors,
        "mean_spearman_pairwise_rank":corr,
        "twoNN_S2":metrology(s)["TwoNN"],
        "twoNN_chart2D":metrology(cart)["TwoNN"]}
def full64_neighbors(x,basis=(0,1,2),k=5):
    x,_=norm(x)
    s,_=norm(x[:,basis])
    valid=1-s[:,2]>=.05
    a=x[valid];s=s[valid]
    d=cdist(a,a);dc=cdist(s,s)
    np.fill_diagonal(d,np.inf);np.fill_diagonal(dc,np.inf)
    ranks=rank_neighbors(d,k);ranks2=rank_neighbors(dc,k)
    return float(np.mean([len(set(x)&set(y))/k for x,y in zip(ranks,ranks2)])),int(valid.sum())
def native_source_summary(states,source):
    records={tuple(r[k] for k in ("panel","article","reverse","swap","side")):r
             for r in source if r.get("stage")=="row"}
    srecords={tuple(r[k] for k in ("panel","article","reverse","swap","side")):r
             for r in states if r.get("stage")=="state"}
    assert len(records)==len(srecords)==192
    report={}
    for panel in PANELS:
        actual=[];physical=[];chart_pref=[];evalcount=0
        for article in range(4):
            for reverse in (False,True):
                for swap in (False,True):
                    pair=[]
                    for side in (0,1):
                        k=(panel,article,reverse,swap,side)
                        r=records[k];q=srecords[k]
                        assert q["target"]==r["target"] and q["greedy"]==r["native_greedy"]
                        assert q["prefix_sha256"]==r["prefix_sha256"]
                        toks=r["tokens"];allsteps=q["physical_steps"]
                        targets=[records[(panel,article,reverse,swap,s)]["target"] for s in (0,1)]
                        if targets[0]==targets[1]:continue
                        entries=[]
                        for t in targets:
                            matches=[i for i,(v,step) in enumerate(zip(q["physical_tokens"],allsteps))
                                     if v==t and step<len(toks)-7]
                            if len(matches)!=1:break
                            entries.append(matches[0])
                        if len(entries)!=2:break
                        final=np.asarray(q["q_trace"][-1],dtype=np.int64)
                        keys=np.asarray([q["physical_keys"][e] for e in entries],dtype=np.int64)
                        # Original Q15 per K64 score, positive source preference only.
                        dot=keys@final
                        scores=(dot+(1<<17))//(1<<18)
                        m=int(scores[0]-scores[1])
                        vec=np.vstack([final,keys]);vec,_=norm(vec)
                        svec,_=norm(vec[:,[0,1,2]])
                        distances=np.arccos(np.clip(svec[1:]@svec[0],-1,1))
                        pred=int(np.argmin(distances))
                        pair.append((side,m,pred,r["native_greedy"]==r["target"]))
                    if len(pair)!=2:continue
                    evalcount+=1
                    physical.append(pair[0][1]>0 and pair[1][1]<0)
                    chart_pref.append(pair[0][2]==0 and pair[1][2]==1)
                    actual.append(pair[0][3] and pair[1][3])
        report[panel]={"eligible_reciprocal_episodes":evalcount,
            "physical_native_reciprocal_count":sum(physical),
            "S2_chart_reciprocal_count":sum(chart_pref),
            "original_native_generated_reciprocal_count":sum(actual),
            "original_native_original_BPE_not_changed":True}
    return report
def run():
    args=sys.argv[1:]
    assert len(args)==6
    stateb=Path(args[0]).read_bytes()
    previousb=Path(args[1]).read_bytes()
    model=Path(args[2]).read_bytes()
    tokenizer=Path(args[3]).read_bytes()
    path=Path(args[4]);manifest=Path(args[5])
    assert sha(stateb)==COMP and sha(gzip.decompress(stateb))==RAW
    assert sha(previousb)==AR019J
    assert sha(model)==MODEL and sha(tokenizer)==TOK
    originals=[json.loads(l) for l in previousb.splitlines()]
    states=[json.loads(l) for l in gzip.decompress(stateb).splitlines()]
    assert len(states)==194
    assert states[0]["schema"]=="ar021/read-only-original-native-QK-state/1"
    assert states[-1]["native_prefixes"]==192 and states[-1]["original_input_steps"]==8208
    assert all(s["native_reference_prepared_exact"] and s["native_writer_key_previous_step_exact"] for s in states[1:-1])
    assert all(len(s["physical_keys"])==len(s["q_trace"])-1 for s in states[1:-1])
    rows=states[1:-1]
    q=np.array([x["q_trace"][-1] for x in rows],dtype=np.float64)
    k=np.array([x["physical_keys"][-1] for x in rows],dtype=np.float64)
    datasets={"native_Q64_final":q,"native_K64_final":k}
    results=[]
    for name,x in datasets.items():
        for basis in ([0,1,2],[17,33,49]):
            chart_result=chart_population(x,name,basis)
            overlap,n=full64_neighbors(x,basis,k=5)
            chart_result["original64_vs_3D_top5_neighbor_overlap"]=overlap
            chart_result["original64_vs_3D_valid"]=n
            results.append(chart_result)
    # Synthetic controls intentionally share fixed deterministic sampling,
    # but fractal controls are synthetic, never a proof language is fractal.
    sier=sierpinski(512)
    app,ncircle=apollonian_approx(512)
    square=RNG.random((512,2))
    cube=RNG.random((512,3))
    high=RNG.random((512,64))
    shuffled=k.copy()
    for j in range(64):
        shuffled[:,j]=shuffled[RNG.permutation(len(shuffled)),j]
    controls={"Sierpinski":sier,"Apollonian_finite_circle_sampling":app,
              "uniform_square":square,"uniform_cube":cube,"uniform_64D":high,
              "native_K64_coordinate_shuffled":shuffled}
    control_metrics={n:metrology(x) for n,x in controls.items()}
    for name,x in (("Sierpinski",sier),("Apollonian_finite_circle_sampling",app),("uniform_square",square)):
        embedded=np.column_stack([x,np.zeros(len(x))])
        embedded,_=norm(embedded)
        # Use true invertible mapping for strictly within S2 (symmetric square
        # rescaling to finite chart); demonstrate no magical dimension collapse.
        pt=(x-np.mean(x,axis=0))/max(np.std(x),1e-6)
        sp=inv_chart(pt)
        recovered=chart(sp)
        control_metrics[name]["stereographic_inverse_forward_max_error"]=float(np.max(np.linalg.norm(recovered-pt,axis=1)))
        control_metrics[name]["stereographic_chart_TwoNN"]=metrology(recovered)["TwoNN"]
    relation=native_source_summary(states,originals)
    preservation=[r for r in results if r["name"]=="native_Q64_final" and r["basis"]==[0,1,2]][0]
    inverse=preservation["inverse_float64_fraction_under_1e-8"]>=.99
    preserved=preservation["original64_vs_3D_top5_neighbor_overlap"]>=.9
    original_recip=sum(x["physical_native_reciprocal_count"] for x in relation.values())
    chart_recip=sum(x["S2_chart_reciprocal_count"] for x in relation.values())
    generated=sum(x["original_native_generated_reciprocal_count"] for x in relation.values())
    full_gate=bool(inverse and preserved and chart_recip>=original_recip and chart_recip>=1 and generated>=1)
    result={"schema":"ar025/native-spherical-chart-packing-falsifier/1",
        "source_model_sha256":MODEL,"source_tokenizer_sha256":TOK,
        "source_original_states_compressed_sha256":COMP,
        "source_original_states_decompressed_sha256":RAW,
        "source_original_ar019j_SHA256":AR019J,"native_original_prefixes":192,
        "native_original_token_steps":8208,
        "no_original_model_inference_rerun":True,
        "no_optimizer_update":True,"S21_TEST_unopened":True,
        "native_chart_populations":results,"synthetic_controls":control_metrics,
        "apollonian_finite_circle_count":ncircle,
        "apollonian_exact_infinite_gasket":False,
        "native_original_actor_binding":relation,
        "all_panels_original_native_reciprocal_physical":original_recip,
        "all_panels_chart_reciprocal_physical":chart_recip,
        "all_panels_original_native_generated_reciprocal":generated,
        "registered_original64_neighbor_preservation_gate":preserved,
        "registered_inverse_reconstruction_gate":inverse,
        "registered_semantic_qualification":full_gate,
        "no_model_promoted":True}
    write(path,result)
    write(manifest,{"original_source_sha256":[COMP,RAW,AR019J,MODEL,TOK],
        "all_192_original_state_rows_verified":True,
        "apollonian_finite_approximation_not_limit":True})
    print(json.dumps({k:v for k,v in result.items() if k not in ("native_chart_populations","synthetic_controls","native_original_actor_binding")},sort_keys=True,indent=2))
if __name__=="__main__":run()
