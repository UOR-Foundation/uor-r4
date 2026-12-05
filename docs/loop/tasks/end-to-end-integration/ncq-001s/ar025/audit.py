#!/usr/bin/env python3
"""Independent AR025 saved-only geometry/source evidence audit.
Uses stdlib and separately reconstructs stereographic charts, neighbor ranks,
inverse and original 64D vs chart retention. Not original native forward.
"""
import gzip,hashlib,json,math,sys
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
C="bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8"
R="b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198"
J="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
P=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
def sha(b):return hashlib.sha256(b).hexdigest()
def unit(v):
    norm=math.sqrt(sum(float(x)**2 for x in v))
    assert norm>0
    return [float(x)/norm for x in v]
def chart(v):
    return (v[0]/(1-v[2]),v[1]/(1-v[2]))
def inverse(v):
    x,y=v;r2=x*x+y*y
    return (2*x/(1+r2),2*y/(1+r2),(r2-1)/(1+r2))
def dist(a,b):return math.sqrt(sum((x-y)**2 for x,y in zip(a,b)))
def knn(v,k):
    result=[]
    for i,x in enumerate(v):
        distances=sorted(((dist(x,y),j) for j,y in enumerate(v) if j!=i))
        result.append(set(j for d,j in distances[:k]))
    return result
def overlap(a,b,k):
    aa=knn(a,k);bb=knn(b,k)
    return sum(len(x&y)/k for x,y in zip(aa,bb))/len(aa)
def physical_score(q,k):
    d=sum(int(a)*int(b) for a,b in zip(q,k))
    return max(-(2**31),min(2**31-1,(d+2**17)//2**18))
def rerun_population(rows,name,basis,reported):
    vecs=[x["q_trace"][-1] if name=="native_Q64_final" else x["physical_keys"][-1] for x in rows]
    normalized=[unit(x) for x in vecs]
    sphere=[unit([v[j] for j in basis]) for v in normalized]
    valid=[i for i,s in enumerate(sphere) if 1-s[2]>=.05]
    assert len(valid)==reported["valid"]
    a=[normalized[i] for i in valid]
    b=[sphere[i] for i in valid]
    c=[chart(v) for v in b]
    inv=[inverse(v) for v in c]
    errors=[dist(x,y) for x,y in zip(b,inv)]
    within=sum(e<1e-8 for e in errors)/len(errors)
    full_overlap=overlap(a,b,5)
    local_overlap=overlap(b,c,5)
    assert abs(full_overlap-reported["original64_vs_3D_top5_neighbor_overlap"])<1e-11
    assert abs(local_overlap-reported["spherical_topk_neighbors_preserved"]["5"])<1e-11
    assert abs(within-reported["inverse_float64_fraction_under_1e-8"])<1e-11
    assert abs(max(errors)-reported["inverse_max_error"])<1e-11
    return {"population":name,"basis":basis,"full64_to_chart_top5":full_overlap,
      "sphere_to_stereographic_top5":local_overlap,"inverse_max_error":max(errors),
      "full64_to_chart_retained_90pct":full_overlap>=.90}
def main():
    raw=Path(sys.argv[1]).read_bytes()
    baseline=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes()
    tokenizer=Path(sys.argv[4]).read_bytes()
    observed=json.loads(Path(sys.argv[5]).read_text())
    destination=Path(sys.argv[6])
    assert (sha(raw),sha(gzip.decompress(raw)),sha(baseline),sha(model),sha(tokenizer))==(C,R,J,M,T)
    assert observed["source_original_states_compressed_sha256"]==C
    assert observed["source_original_ar019j_SHA256"]==J
    states=[json.loads(line) for line in gzip.decompress(raw).splitlines()]
    source=[json.loads(line) for line in baseline.splitlines() if line]
    assert states[0]["schema"]=="ar021/read-only-original-native-QK-state/1"
    assert states[-1]["native_prefixes"]==192 and states[-1]["original_input_steps"]==8208
    rows=states[1:-1]
    assert len(rows)==192
    for x in rows:
        assert x["native_reference_prepared_exact"] and x["native_writer_key_previous_step_exact"]
        assert len(x["q_trace"])==len(x["physical_keys"])+1
        assert all(len(v)==64 for v in x["q_trace"])
        assert all(len(v)==64 for v in x["physical_keys"])
    checks=[rerun_population(rows,v["name"],v["basis"],v) for v in observed["native_chart_populations"]]
    assert len(checks)==4
    original={tuple(x[k] for k in ("panel","article","reverse","swap","side")):x
        for x in source if x.get("stage")=="row"}
    native={tuple(x[k] for k in ("panel","article","reverse","swap","side")):x for x in rows}
    assert len(original)==len(native)==192
    aggregate={}
    matched=0
    for panel in P:
        eligible=phys=charted=generated=0
        for article in range(4):
            for reverse in (False,True):
                for swap in (False,True):
                    sides=[]
                    for side in (0,1):
                        k=(panel,article,reverse,swap,side)
                        o=original[k];s=native[k]
                        assert s["target"]==o["target"] and s["greedy"]==o["native_greedy"]
                        assert s["prefix_sha256"]==o["prefix_sha256"]
                        tids=[original[panel,article,reverse,swap,i]["target"] for i in (0,1)]
                        if tids[0]==tids[1]:break
                        entries=[]
                        for tid in tids:
                            pos=[i for i,(v,step) in enumerate(zip(s["physical_tokens"],s["physical_steps"]))
                                 if v==tid and step<len(o["tokens"])-7]
                            if len(pos)!=1:break
                            entries.append(pos[0])
                        if len(entries)!=2:break
                        query=s["q_trace"][-1]
                        keys=[s["physical_keys"][e] for e in entries]
                        margin=physical_score(query,keys[0])-physical_score(query,keys[1])
                        q3=unit(query[:3])
                        k3=[unit(v[:3]) for v in keys]
                        selected=int(dist(q3,k3[1])<dist(q3,k3[0]))
                        sides.append((side,margin,selected,o["native_greedy"]==o["target"]))
                    if len(sides)!=2:continue
                    assert [x[0] for x in sides]==[0,1]
                    eligible+=1;matched+=1
                    phys+=int(sides[0][1]>0 and sides[1][1]<0)
                    charted+=int(sides[0][2]==0 and sides[1][2]==1)
                    generated+=int(sides[0][3] and sides[1][3])
        value=observed["native_original_actor_binding"][panel]
        assert eligible==value["eligible_reciprocal_episodes"]
        assert phys==value["physical_native_reciprocal_count"]
        assert charted==value["S2_chart_reciprocal_count"]
        assert generated==value["original_native_generated_reciprocal_count"]
        aggregate[panel]={"eligible":eligible,"native_physical":phys,
                          "chart_physical":charted,"native_generated":generated}
    assert matched==96
    preserved=checks[0]["full64_to_chart_retained_90pct"]
    inverse_ok=checks[0]["inverse_max_error"]<1e-8
    orig=sum(v["native_physical"] for v in aggregate.values())
    c=sum(v["chart_physical"] for v in aggregate.values())
    generated=sum(v["native_generated"] for v in aggregate.values())
    semantic=preserved and inverse_ok and c>=orig and c>=1 and generated>=1
    assert observed["registered_original64_neighbor_preservation_gate"]==preserved
    assert observed["registered_inverse_reconstruction_gate"]==inverse_ok
    assert observed["registered_semantic_qualification"]==semantic
    assert observed["all_panels_original_native_reciprocal_physical"]==orig
    assert observed["all_panels_chart_reciprocal_physical"]==c
    assert observed["all_panels_original_native_generated_reciprocal"]==generated
    assert observed["no_optimizer_update"] and observed["no_model_promoted"] and observed["S21_TEST_unopened"]
    controls=observed["synthetic_controls"]
    assert len(controls)==6
    true=math.log(3)/math.log(2)
    assert abs(controls["Sierpinski"]["TwoNN"]-true)<.35
    assert abs(controls["Sierpinski"]["stereographic_chart_TwoNN"]-controls["Sierpinski"]["TwoNN"])<1e-8
    assert abs(controls["uniform_square"]["stereographic_chart_TwoNN"]-controls["uniform_square"]["TwoNN"])<1e-8
    assert controls["Apollonian_finite_circle_sampling"]["n"]==512
    assert observed["apollonian_exact_infinite_gasket"] is False
    assert observed["apollonian_finite_circle_count"]==143
    result={"schema":"ar025/independent-original-native-chart-packing-audit/1",
       "original_source_SHA256":[M,T,C,R,J],
       "independent_reparsed_original_native_192_streams":True,
       "native_token_steps_verified_from_original_seal":8208,
       "chart_inverse_and_fixed_3D_QK_neighbor_rank_independently_reimplemented":True,
       "all_4_native_QK_basis_chart_results_recomputed":True,
       "all_96_original_native_actor_key_pairs_and_chart_elections_recomputed":True,
       "original_native_forward_independently_reimplemented":False,
       "no_learned_geometric_transport_in_this_study":True,
       "known_Sierpinski_true_dimension":true,
       "finite_sample_estimators_are_not_Hausdorff_proofs":True,
       "Apollonian_control_is_approximate_finite_circle_sampling":True,
       "full64_to_chart_top5_neighbor_overlap":checks[0]["full64_to_chart_top5"],
       "sphere_to_chart_top5_neighbor_overlap":checks[0]["sphere_to_stereographic_top5"],
       "chart_inverse_max_error":checks[0]["inverse_max_error"],
       "recomputed_4_chart_populations":checks,
       "panel_actor_pairs":aggregate,
       "total_eligible_actor_pairs":matched,
       "total_chart_reciprocal_physical_source_pairs":c,
       "total_actual_original_native_reciprocal_generated_pairs":generated,
       "registered_full_semantic_gate_passed":semantic,
       "model_promoted":False,
       "S21_TEST_unopened":True}
    destination.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k not in ("recomputed_4_chart_populations","panel_actor_pairs")},sort_keys=True,indent=2))
if __name__=="__main__":main()
