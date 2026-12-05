#!/usr/bin/env python3
"""Independent exact integer AR026b constraint-training and source identity audit.
It does NOT reimplement original ButterflyV4 BPTT/forward/AdamW.
"""
import collections,gzip,hashlib,json,math,sys
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
R="b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198"
C="bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8"
D="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
N="e4c075c2b4daa98bd69736786da6982c97e6ff5c5d47a3b353a82ccd332b2921"
OLDW="1c1b02ec449a0aabc55438b0d220bffb227d1a247e4397e50e6c0ac8ac552673"
H=(1,2,4)
def sha(b):return hashlib.sha256(b).hexdigest()
def wsha(w):return sha(b"".join(int(x).to_bytes(4,"little",signed=True) for x in w))
def varsha(v):return sha(b"".join(int(x).to_bytes(16,"little",signed=True) for x in v))
def clip(v):return max(-4096,min(4096,v))
def div(a,b):return a//b if a>=0 else -((-a)//b)
def quant(x):return clip(div(x,512))
def pred(w,x):return [clip(div(w[d]*x[(d-1)%64],256)+w[d+64]) for d in range(64)]
def parse(raw):
    records=[json.loads(line) for line in raw.splitlines()]
    assert records[0]["model_sha256"]==M and records[0]["tokenizer_sha256"]==T
    assert records[0]["data_sha256"]==D
    assert records[-1]["native_prefixes"]==192 and records[-1]["original_input_steps"]==8208
    rows=[]
    for v in records[1:-1]:
        assert v["stage"]=="state" and v["native_reference_prepared_exact"] and v["native_writer_key_previous_step_exact"]
        q=[[quant(int(x)) for x in frame] for frame in v["q_trace"]]
        assert all(len(f)==64 for f in q)
        rows.append({"panel":v["panel"],"article":v["article"],
            "reverse":v["reverse"],"swap":v["swap"],"side":v["side"],
            "target":v["target"],"greedy":v["greedy"],
            "prefix_sha256":v["prefix_sha256"],"q":q,"original_q_raw":v["q_trace"][-1],
            "physical_tokens":v["physical_tokens"],"physical_steps":v["physical_steps"],
            "physical_keys":v["physical_keys"]})
    assert len(rows)==192 and sum(len(r["q"]) for r in rows)==8208
    return rows
def floorstats(train):
    sx=[0]*64;sy=[0]*64;sx2=[0]*64;sy2=[0]*64;n=0
    for row in train:
        for h in H:
            for t in range(len(row["q"])-h):
                x=row["q"][t];y=row["q"][t+h];n+=1
                for d in range(64):
                    src=x[(d-1)%64];target=y[d]
                    sx[d]+=src;sy[d]+=target
                    sx2[d]+=src*src;sy2[d]+=target*target
    assert n==11448
    vsource=[n*sx2[d]-sx[d]*sx[d] for d in range(64)]
    vtarget=[n*sy2[d]-sy[d]*sy[d] for d in range(64)]
    assert all(x>=0 for x in vsource+vtarget)
    floors=[];saturated=0
    for source,target in zip(vsource,vtarget):
        numerator=16384*target;denominator=max(source,1)
        if numerator>1024*1024*denominator:
            floors.append(1024);saturated+=1;continue
        low,high=0,1024
        while low<high:
            mid=(low+high)//2
            if mid*mid*denominator>=numerator:high=mid
            else:low=mid+1
        floors.append(min(1024,max(128,low)))
    return n,vsource,vtarget,floors,saturated
def train(rows,wrong,fl=None):
    w=[256]*64+[0]*64
    losses=updates=pairs=project=0
    for _ in range(8):
        for row in rows:
            q=row["q"]
            for h in H:
                for t in range(len(q)-h):
                    x=q[t]
                    truth=q[(t+h+7)%len(q)] if wrong else q[t+h]
                    p=pred(w,x)
                    losses+=sum(abs(v-u) for v,u in zip(truth,p))
                    pairs+=1
                    for d in range(64):
                        err=truth[d]-p[d]
                        if abs(err)<=32:continue
                        s=(err>0)-(err<0)
                        src=x[(d-1)%64]
                        sig=(src>0)-(src<0)
                        w[d]=clip(w[d]+s*sig)
                        w[64+d]=clip(w[64+d]+s)
                        updates+=1
                        if fl is not None and abs(w[d])<fl[d]:
                            w[d]=-fl[d] if w[d]<0 else fl[d]
                            project+=1
    return w,losses,updates,pairs,project
def contrast_train(rows,wrong,floors):
    w=[256]*64+[0]*64
    loss=updates=pairs=activated=projected=0
    for _ in range(8):
        for r in rows:
            q=r["q"]
            for h in H:
                for t in range(len(q)-h):
                    x=q[t];plus=q[t+h];minus=q[(t+h+7)%len(q)]
                    positive,negative=(minus,plus) if wrong else (plus,minus)
                    output=pred(w,x)
                    dp=sum(abs(a-b) for a,b in zip(positive,output))
                    dn=sum(abs(a-b) for a,b in zip(negative,output))
                    loss+=dp;pairs+=1
                    if dp+256<=dn:continue
                    activated+=1
                    for d in range(64):
                        signp=(positive[d]-output[d]>0)-(positive[d]-output[d]<0)
                        signn=(negative[d]-output[d]>0)-(negative[d]-output[d]<0)
                        direction=signp-signn
                        if not direction:continue
                        src=x[(d-1)%64]
                        signsrc=(src>0)-(src<0)
                        w[d]=clip(w[d]+direction*signsrc)
                        w[64+d]=clip(w[64+d]+direction)
                        updates+=1
                        if abs(w[d])<floors[d]:
                            w[d]=-floors[d] if w[d]<0 else floors[d]
                            projected+=1
    return w,loss,updates,pairs,activated,projected
def contrast_ranking(rows,arm,w,h):
    pairs=correct=margin=ties=pos=neg=0
    for r in rows:
        q=r["q"]
        for t in range(len(q)-h):
            v=[0]*64 if arm=="zero" else pred(w,q[t])
            dp=sum(abs(a-b) for a,b in zip(v,q[t+h]))
            dn=sum(abs(a-b) for a,b in zip(v,q[(t+h+7)%len(q)]))
            pairs+=1;pos+=dp;neg+=dn
            correct+=int(dp<dn)
            ties+=int(dp==dn)
            margin+=int(dp+256<=dn)
    return {"stage":"strict_ranking","arm":arm,"horizon":h,
        "pairs":pairs,"correct_order":correct,"margin_pass":margin,
        "exact_distance_ties":ties,"true_future_total_L1":pos,
        "negative_total_L1":neg}
def measure(rows,arm,w,h):
    total=0;n=0
    ys=[0]*64;ys2=[0]*64;ps=[0]*64;ps2=[0]*64
    for row in rows:
        q=row["q"]
        for t in range(len(q)-h):
            truth=q[t+h]
            y=[0]*64 if arm=="zero" else pred(w,q[t])
            n+=1
            total+=sum(abs(a-b) for a,b in zip(y,truth))
            for d in range(64):
                a=truth[d];b=y[d]
                ys[d]+=a;ys2[d]+=a*a
                ps[d]+=b;ps2[d]+=b*b
    kept=constant=0
    for d in range(64):
        orig=n*ys2[d]-ys[d]*ys[d]
        guess=n*ps2[d]-ps[d]*ps[d]
        if orig<=0:continue
        kept+=int(guess*4>=orig)
        constant+=int(guess==0)
    return {"stage":"strict_metric","arm":arm,"horizon":h,
        "pairs":n,"total_L1":total,"mean_L1_x_1000":1000*total//n,
        "var_retained_25pct_dimensions":kept,"constant_dimensions":constant}
def key(v):return (v["panel"],v["article"],v["reverse"],v["swap"],v["side"])
def kv_score(q,k):
    assert len(q)==len(k)==64
    val=(sum(int(x)*int(y) for x,y in zip(q,k))+(1<<17))//(1<<18)
    return max(-(1<<31),min((1<<31)-1,val))
def source_election(rows,original_bpe,strict_pred,arms):
    canonical={key(r):r for r in original_bpe if r.get("stage")=="row"}
    original={key(r):r for r in rows}
    assert len(canonical)==len(original)==192
    for k,r in original.items():
        a=canonical[k]
        assert r["target"]==a["target"] and r["greedy"]==a["native_greedy"]
        assert r["prefix_sha256"]==a["prefix_sha256"]
    predictions={(x["arm"],key(x)):x for x in strict_pred}
    assert len(predictions)==len(strict_pred)==len(arms)*96
    metrics={a:{"eligible":0,"reciprocal_predicted_physical":0,
                "first_source_predicted":0,"second_source_predicted":0,
                "reciprocal_original_physical":0,
                "original_native_generated_reciprocal":0} for a in arms}
    decisions=[]
    for arm in arms:
        for panel in ("control","variable_clause","passive_voice",
                      "pronoun_reference","two_hop_container","repeated_actor_distractors"):
            for article in (2,3):
                for reverse in (False,True):
                    for swap in (False,True):
                        left=(panel,article,reverse,swap,0)
                        right=(panel,article,reverse,swap,1)
                        r0,r1=original[left],original[right]
                        v0=canonical[left];v1=canonical[right]
                        assert v0["target"]!=v1["target"]
                        pairs=[]
                        for side,r,v in [(0,r0,v0),(1,r1,v1)]:
                            # Only offline grader can identify two fact object source
                            # entries, never used by native predictor/optimizer.
                            entry=[]
                            for objectid in [v0["target"],v1["target"]]:
                                allowed=[i for i,(tok,step) in enumerate(zip(r["physical_tokens"],r["physical_steps"]))
                                    if tok==objectid and step<len(v["tokens"])-7]
                                assert len(allowed)==1,(arm,panel,article,reverse,swap,side,objectid,len(allowed))
                                entry.append(allowed[0])
                            fixedkeys=[r["physical_keys"][e] for e in entry]
                            query=predictions[arm,key(r)]
                            assert query["original_native_greedy"]==r["greedy"]
                            assert query["original_BPE_target"]==r["target"]
                            assert query["no_target_BPE_in_predictor"]
                            assert query["original_last_Q64_quantized"]==r["q"][-1]
                            source=[x*512 for x in query["q64_predicted_quantized"]]
                            # Original full-Q64 reference is preserved in the original
                            # archive in exact i32 form and must be passed separately
                            # for comparisons by the caller.
                            score0=kv_score(source,fixedkeys[0])
                            score1=kv_score(source,fixedkeys[1])
                            original_q=r["original_q_raw"]
                            os0=kv_score(original_q,fixedkeys[0])
                            os1=kv_score(original_q,fixedkeys[1])
                            pairs.append({"side":side,"pred_margin":score0-score1,
                                          "original_quant_margin":os0-os1,
                                          "actual_correct":r["target"]==r["greedy"],
                                          "k0":fixedkeys[0],"k1":fixedkeys[1]})
                        assert pairs[0]["k0"]==pairs[1]["k0"]
                        assert pairs[0]["k1"]==pairs[1]["k1"]
                        m=metrics[arm]
                        m["eligible"]+=1
                        physical=pairs[0]["pred_margin"]>0 and pairs[1]["pred_margin"]<0
                        orig=pairs[0]["original_quant_margin"]>0 and pairs[1]["original_quant_margin"]<0
                        generated=pairs[0]["actual_correct"] and pairs[1]["actual_correct"]
                        m["reciprocal_predicted_physical"]+=int(physical)
                        m["reciprocal_original_physical"]+=int(orig)
                        m["original_native_generated_reciprocal"]+=int(generated)
                        m["first_source_predicted"]+=int((pairs[0]["pred_margin"]>0 if not reverse else pairs[1]["pred_margin"]<0))
                        m["second_source_predicted"]+=int((pairs[1]["pred_margin"]<0 if not reverse else pairs[0]["pred_margin"]>0))
                        decisions.append({"arm":arm,"panel":panel,"article":article,
                           "reverse":reverse,"swap":swap,"pred_margin_actor0":pairs[0]["pred_margin"],
                           "pred_margin_actor1":pairs[1]["pred_margin"],
                           "reciprocal_predicted":physical,"original_native_reciprocal_generated":generated})
    assert all(x["eligible"]==48 for x in metrics.values())
    return metrics,decisions
def main():
    raw=Path(sys.argv[1]).read_bytes()
    original=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes()
    tokenizer=Path(sys.argv[4]).read_bytes()
    bpe=Path(sys.argv[5]).read_bytes()
    dst=Path(sys.argv[6])
    assert sha(raw)==N and sha(original)==R and sha(model)==M and sha(tokenizer)==T
    assert sha(bpe)==D
    evidence=[json.loads(line) for line in raw.splitlines()]
    counts=collections.Counter(x["stage"] for x in evidence)
    assert counts=={"seal":1,"train_floor_seal":1,"training_seal":3,
        "contrast_training_seal":2,
        "training_complete_seal":1,"strict_metric":21,"strict_ranking":21,
        "strict_query_prediction":672,"summary":1},counts
    header=evidence[0]
    assert header["schema"]=="ar026c/contrastive-integer-native-Q64/1"
    assert (header["original_model_sha256"],header["tokenizer_sha256"])==(M,T)
    assert header["original_state_receipt_uncompressed_sha256"]==R
    assert header["original_input_BPE_sha256"]==D
    assert header["train_articles"]==[0,1] and header["strict_articles"]==[2,3]
    assert header["original_native_token_steps"]==8208
    assert header["original_native_streams"]==192 and header["train_streams"]==header["strict_streams"]==96
    assert header["dim"]==64 and header["horizons"]==list(H)
    assert header["epochs"]==8 and header["parameters"]==128
    assert header["floor_min"]==128 and header["floor_max"]==1024
    assert header["variance_threshold_quarter"] and header["no_original_native_model_update"]
    assert header["S21_TEST_unopened"] and header["no_source_index_in_training"]
    streams=parse(original)
    trainrows=[x for x in streams if x["article"]<2]
    strictrows=[x for x in streams if x["article"]>=2]
    assert len(trainrows)==len(strictrows)==96
    pairs,vs,vy,floors,saturated=floorstats(trainrows)
    stamp=evidence[1]
    assert stamp["stage"]=="train_floor_seal"
    assert stamp["train_pairs"]==pairs==11448 and stamp["floor"]==floors
    assert stamp["floor_sha256"]==wsha(floors)
    assert stamp["train_source_variance"]==[str(x) for x in vs]
    assert stamp["train_target_variance"]==[str(x) for x in vy]
    assert stamp["source_variance_sha256"]==varsha(vs)
    assert stamp["target_variance_sha256"]==varsha(vy)
    assert stamp["floor_max_saturation"]==saturated
    assert stamp["only_train_source_used"]
    trained={}
    trials=[("unconstrained_correct",False,None),
            ("floor_correct",False,floors),
            ("floor_shuffled",True,floors)]
    saved_train={x["arm"]:x for x in evidence if x["stage"]=="training_seal"}
    assert set(saved_train)=={x[0] for x in trials}
    for name,wrong,fl in trials:
        w,l,u,p,project=train(trainrows,wrong,fl)
        saved=saved_train[name]
        assert saved["train_total_L1"]==l
        assert saved["train_updates"]==u
        assert saved["train_pairs"]==p==91584
        assert saved["floor_projections"]==project
        assert saved["weights"]==w
        assert saved["weights_sha256"]==wsha(w)
        assert saved["before_strict"]
        if name=="unconstrained_correct":
            assert saved["prior_AR026_weight_sha256_matched"]
            assert wsha(w)==OLDW
        else:
            assert saved["posttrain_below_variance_floor"]==sum(abs(w[d])<floors[d] for d in range(64))
        trained[name]=w
    for name,wrong in [("contrast_correct",False),("contrast_shuffled",True)]:
        w,l,u,p,a,project=contrast_train(trainrows,wrong,floors)
        saved=next(x for x in evidence if x["stage"]=="contrast_training_seal" and x["arm"]==name)
        assert saved["train_total_positive_L1"]==l
        assert saved["train_updates"]==u and saved["train_pairs"]==p==91584
        assert saved["margin_activated_pairs"]==a and saved["floor_projections"]==project
        assert saved["weights_sha256"]==wsha(w) and saved["weights"]==w
        assert saved["before_strict"]
        trained[name]=w
    arms=["zero","identity","unconstrained_correct","floor_correct","floor_shuffled","contrast_correct","contrast_shuffled"]
    weights={"zero":[0]*128,"identity":[256]*64+[0]*64,**trained}
    complete=next(x for x in evidence if x["stage"]=="training_complete_seal")
    assert complete["arms"]==arms
    assert complete["weights_sha256s"]==[{"arm":a,"hash":wsha(weights[a])} for a in arms]
    assert complete["no_strict_label_in_gradients"] and complete["all_trained_before_strict"]
    assert evidence.index(complete)<min(i for i,x in enumerate(evidence) if x["stage"]=="strict_metric")
    metrics={}
    saved_metrics={(x["arm"],x["horizon"]):x for x in evidence if x["stage"]=="strict_metric"}
    assert set(saved_metrics)=={(a,h) for a in arms for h in H}
    for arm in arms:
        for h in H:
            result=measure(strictrows,arm,weights[arm],h)
            assert result==saved_metrics[arm,h],(arm,h,result,saved_metrics[arm,h])
            metrics[arm,h]=result
    rankings={}
    saved_rankings={(x["arm"],x["horizon"]):x for x in evidence if x["stage"]=="strict_ranking"}
    assert set(saved_rankings)=={(a,h) for a in arms for h in H}
    for arm in arms:
        for h in H:
            result=contrast_ranking(strictrows,arm,weights[arm],h)
            assert result==saved_rankings[arm,h],(arm,h,result,saved_rankings[arm,h])
            rankings[arm,h]=result
    contrast_variance=all(metrics["contrast_correct",h]["var_retained_25pct_dimensions"]>=32 for h in H)
    contrast_future_l1=all(metrics["contrast_correct",h]["total_L1"]*100<=metrics["contrast_shuffled",h]["total_L1"]*95 for h in H)
    contrast_ranking_pass=True
    for h in H:
        positive=rankings["contrast_correct",h]["correct_order"]
        count=rankings["contrast_correct",h]["pairs"]
        base=rankings["floor_correct",h]["correct_order"]
        shuffled=rankings["contrast_shuffled",h]["correct_order"]
        contrast_ranking_pass &= (positive*100>=count*60 and
            positive*100>=base*100+count*10 and
            positive*100>=shuffled*100+count*10)
    assert not contrast_ranking_pass and contrast_variance and contrast_future_l1
    noncollapse=all(metrics["floor_correct",h]["var_retained_25pct_dimensions"]>=32 for h in H)
    predictive=all(metrics["floor_correct",h]["total_L1"]*100<=metrics["identity",h]["total_L1"]*95
                and metrics["floor_correct",h]["total_L1"]*100<=metrics["floor_shuffled",h]["total_L1"]*95 for h in H)
    assert noncollapse and not predictive
    strict_pred=[x for x in evidence if x["stage"]=="strict_query_prediction"]
    assert len(strict_pred)==672
    keys={key(x):x for x in strictrows}
    actual_generated=0
    for row in strictrows:
        actual_generated+=int(row["target"]==row["greedy"])
    paired_generated=sum(strictrows[i]["target"]==strictrows[i]["greedy"] and strictrows[i+1]["target"]==strictrows[i+1]["greedy"] for i in range(0,96,2))
    assert actual_generated==paired_generated==0
    assert len({(x["arm"],key(x)) for x in strict_pred})==672
    for x in strict_pred:
        r=keys[key(x)]
        assert x["original_BPE_target"]==r["target"]
        assert x["original_native_greedy"]==r["greedy"]
        assert x["original_last_Q64_quantized"]==r["q"][-1]
        assert x["no_target_BPE_in_predictor"]
        true=[0]*64 if x["arm"]=="zero" else pred(weights[x["arm"]],r["q"][-2])
        assert x["q64_predicted_quantized"]==true
    scores,decisions=source_election(streams,[json.loads(l) for l in bpe.splitlines()],strict_pred,arms)
    summary=evidence[-1]
    assert summary["stage"]=="summary"
    assert summary["contrast_variance_pass"]==contrast_variance
    assert summary["contrast_future_L1_pass"]==contrast_future_l1
    assert summary["contrast_ranking_pass"]==contrast_ranking_pass
    assert summary["contrast_latent_qualified"]==(contrast_variance and contrast_future_l1 and contrast_ranking_pass)
    assert summary["latent_anti_collapse_pass"]==noncollapse
    assert summary["latent_predictive_loss_pass"]==predictive
    assert summary["latent_feasibility_pass"]==(noncollapse and predictive)
    assert summary["original_native_BPE_correct_strict96"]==actual_generated
    assert summary["original_native_BPE_reciprocal_strict48"]==paired_generated
    assert not summary["original_native_full_GLM_gate"]
    assert summary["ordinary_native_nondegradation_vacuous_original_unchanged"]
    assert summary["frozen_original_model_unchanged"] and summary["no_checkpoint_promoted"] and summary["S21_TEST_unopened"]
    report={"schema":"ar026c/independent-integer-contrastive-source-reconstruction-audit/1",
        "original_ar026c_full_receipt_independently_recomputed":True,
        "all_21_strict_future_rankings_independently_recomputed":True,
        "contrastive_variance_pass":contrast_variance,
        "contrastive_ranking_pass":contrast_ranking_pass,
        "contrastive_future_L1_pass":contrast_future_l1,
        "contrastive_full_latent_qualified":contrast_variance and contrast_future_l1 and contrast_ranking_pass,
        "contrastive_rankings":[rankings[a,h] for a in arms for h in H],
        "original_rust_receipt_sha256":N,"frozen_checkpoint_sha256":M,
        "original_tokenizer_sha256":T,"original_native_Q64_receipt_decompressed_sha256":R,
        "original_BPE_inputs_sha256":D,
        "all_original_192_causal_state_streams_reparsed":True,
        "all_5_integer_training_trajectories_and_final_128D_weights_independently_recomputed":True,
        "all_21_original_strict_horizon_metrics_and_variance_recomputed":True,
        "all_672_strict_query_predictions_independently_recomputed":True,
        "native_ButterflyV4_full_forward_BPTT_AdamW_independently_implemented":False,
        "original_native_forward_source_is_prior_AR021":True,
        "train_moment_pairs":pairs,"floor_sha256":wsha(floors),
        "training":{a:{"final_weight_sha256":wsha(weights[a]),
            "updates":(saved_train[a] if a in saved_train else next(x for x in evidence if x["stage"]=="contrast_training_seal" and x["arm"]==a))["train_updates"],
            "floor_projections":(saved_train[a] if a in saved_train else next(x for x in evidence if x["stage"]=="contrast_training_seal" and x["arm"]==a))["floor_projections"]} for a in trained},
        "strict_metrics":[metrics[a,h] for a in arms for h in H],
        "actor_reciprocity":scores,
        "actor_pair_decisions":decisions,
        "native_unchanged_BPE_correct_strict96":actual_generated,
        "native_unchanged_BPE_reciprocal_strict48":paired_generated,
        "latent_variance_gate":noncollapse,"latent_predictive_gate":predictive,
        "full_GLM_gate":False,"no_model_promoted":True,"S21_TEST_unopened":True}
    dst.write_text(json.dumps(report,sort_keys=True,indent=2)+"\n")
    print(json.dumps({k:v for k,v in report.items() if k not in ("actor_pair_decisions","strict_metrics")},indent=2,sort_keys=True))
if __name__=="__main__":main()
