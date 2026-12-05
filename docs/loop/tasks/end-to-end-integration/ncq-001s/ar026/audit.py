#!/usr/bin/env python3
"""Independent exact AR026 integer predictor training/evaluation replay.
No original Butterfly native forward or BPTT reimplementation.
"""
import json,sys,gzip,hashlib,collections
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
N="16cc5d9ace4c3b21010ba4f67bf1c455bf438144b52e64a8328f1ab2f0c00bd2"
R="b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198"
C="bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8"
D="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
H=(1,2,4);DIM=64
def sha(b):return hashlib.sha256(b).hexdigest()
def clip(v,a=-4096,b=4096):return min(b,max(a,v))
def trunc(a,b):return a//b if a>=0 else -((-a)//b)
def quant(a):return clip(trunc(int(a),512))
def wbytes(w):return b"".join(int(i).to_bytes(4,"little",signed=True) for i in w)
def predict(w,v):
    return [clip(trunc(w[d]*v[(d-1)%64],256)+w[64+d]) for d in range(64)]
def points(rows):
    for r in rows:
        yield {
            "article":r["article"],"target":r["target"],"greedy":r["greedy"],
            "panel":r["panel"],"q":[[quant(a) for a in x] for x in r["q_trace"]]}
def train(rows,wrong):
    w=[256]*64+[0]*64
    l1=updates=pairs=0
    for _ in range(8):
        for r in rows:
            q=r["q"]
            for h in H:
                for t in range(len(q)-h):
                    inp=q[t]
                    truth=q[(t+h+7)%len(q)] if wrong else q[t+h]
                    actual=predict(w,inp)
                    l1+=sum(abs(y-x) for y,x in zip(truth,actual))
                    pairs+=1
                    for d in range(64):
                        err=truth[d]-actual[d]
                        if abs(err)<=32:continue
                        sign=(err>0)-(err<0)
                        src=inp[(d-1)%64]
                        signsrc=(src>0)-(src<0)
                        w[d]=clip(w[d]+sign*signsrc)
                        w[64+d]=clip(w[64+d]+sign)
                        updates+=1
    return w,l1,updates,pairs
def evaluate(rows,arm,w,h):
    sum_loss=0
    ys=[0]*64;ys2=[0]*64;ps=[0]*64;ps2=[0]*64
    n=0
    for r in rows:
        q=r["q"]
        for t in range(len(q)-h):
            x=q[t+h]
            y=[0]*64 if arm=="zero" else predict(w,q[t])
            n+=1
            sum_loss+=sum(abs(v-p) for v,p in zip(x,y))
            for d in range(64):
                ys[d]+=x[d];ys2[d]+=x[d]*x[d]
                ps[d]+=y[d];ps2[d]+=y[d]*y[d]
    kept=collapsed=0
    for d in range(64):
        original=n*ys2[d]-ys[d]*ys[d]
        predicted=n*ps2[d]-ps[d]*ps[d]
        if original<=0:continue
        kept+=int(4*predicted>=original)
        collapsed+=int(predicted==0)
    return {"stage":"strict_metric","arm":arm,"horizon":h,"pairs":n,
        "total_L1":sum_loss,"mean_L1_x_1000":1000*sum_loss//n,
        "var_retained_25pct_dimensions":kept,"constant_dimensions":collapsed}
def main():
    raw=Path(sys.argv[1]).read_bytes()
    original=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes()
    tok=Path(sys.argv[4]).read_bytes()
    dest=Path(sys.argv[5])
    assert sha(raw)==N and sha(original)==R and sha(model)==M and sha(tok)==T
    records=[json.loads(l) for l in raw.splitlines()]
    assert collections.Counter(x["stage"] for x in records)=={
        "seal":1,"training_seal":2,"strict_metric":12,"summary":1}
    frozen=[json.loads(l) for l in original.splitlines()]
    assert len(frozen)==194
    assert frozen[0]["model_sha256"]==M and frozen[0]["tokenizer_sha256"]==T
    assert frozen[0]["data_sha256"]==D
    assert frozen[-1]["native_prefixes"]==192 and frozen[-1]["original_input_steps"]==8208
    parsed=list(points(frozen[1:-1]))
    assert len(parsed)==192
    trainrows=[r for r in parsed if r["article"] in (0,1)]
    heldout=[r for r in parsed if r["article"] in (2,3)]
    assert len(trainrows)==len(heldout)==96
    seal=records[0]
    assert seal["schema"]=="ar026/native-integer-latent-predictor/1"
    assert seal["source_original_state_decompressed_sha256"]==R
    assert seal["original_checkpoint_sha256"]==M and seal["tokenizer_sha256"]==T
    assert seal["train_articles"]==[0,1] and seal["strict_articles"]==[2,3]
    assert seal["train_streams"]==seal["strict_streams"]==96
    assert seal["native_input_steps"]==8208
    assert seal["dim"]==64 and seal["horizons"]==list(H)
    assert seal["epochs"]==8 and seal["predictor_parameters"]==128
    assert seal["original_forward_weights_frozen"] and seal["no_original_BPTT_claim"]
    assert seal["no_gold_source_addresses"] and seal["S21_TEST_unopened"]
    trainchecks={}
    weights={}
    for r in (r for r in records if r["stage"]=="training_seal"):
        wrong=r["arm"]=="shuffled_target"
        w,l1,updates,pairs=train(trainrows,wrong)
        assert w==r["weights"]
        assert sha(wbytes(w))==r["weights_sha256"]
        assert (l1,updates,pairs)==(r["train_total_L1"],r["train_updates"],r["train_pairs"])
        assert r["before_strict"]
        weights[r["arm"]]=w
        trainchecks[r["arm"]]={"loss":l1,"updates":updates,"pairs":pairs,"weights_sha256":sha(wbytes(w))}
    assert set(weights)=={"correct","shuffled_target"}
    fixed=[256]*64+[0]*64
    zero=[0]*128
    measured={}
    original_metrics=[r for r in records if r["stage"]=="strict_metric"]
    assert len(original_metrics)==12
    for arm,w in [("zero",zero),("identity",fixed),("correct",weights["correct"]),
                  ("shuffled_target",weights["shuffled_target"])]:
        for h in H:
            k=(arm,h)
            calc=evaluate(heldout,arm,w,h)
            saved=next(r for r in original_metrics if r["arm"]==arm and r["horizon"]==h)
            assert calc==saved,(k,calc,saved)
            measured[k]=calc
    latent=True
    for h in H:
        c=measured["correct",h]["total_L1"]
        i=measured["identity",h]["total_L1"]
        s=measured["shuffled_target",h]["total_L1"]
        kept=measured["correct",h]["var_retained_25pct_dimensions"]
        latent &= c*100<=i*95 and c*100<=s*95 and kept>=32
    strict_generated=sum(r["target"]==r["greedy"] for r in heldout)
    paired=sum(heldout[i]["target"]==heldout[i]["greedy"] and heldout[i+1]["target"]==heldout[i+1]["greedy"] for i in range(0,96,2))
    tail=records[-1]
    assert tail["stage"]=="summary" and tail["latent_feasibility_pass"]==latent
    assert tail["native_generated_correct_BPE_strict96"]==strict_generated
    assert tail["native_generated_reciprocal_strict48"]==paired
    assert tail["full_native_GLM_qualification"]==bool(latent and strict_generated>=1 and paired>=2)
    assert tail["original_model_unchanged"] and tail["S21_TEST_unopened"] and tail["no_checkpoint_promoted"]
    report={"schema":"ar026/independent-integer-latent-predictor-audit/1",
       "original_native_receipt_sha256":N,"original_Q64_archive_decompressed_sha256":R,
       "frozen_model_sha256":M,"tokenizer_sha256":T,
       "original_native_forward_independently_reimplemented":False,
       "separate_128_parameter_integer_optimizer_independently_reimplemented":True,
       "original_native_integer_adamW_or_BPTT_executed":False,
       "all_192_original_streams_and_8208_native_steps_crosschecked":True,
       "all_training_parameter_hashes_losses_updates_rebuilt":True,
       "all_twelve_strict_horizon_metrics_and_variances_rebuilt":True,
       "training":trainchecks,"strict":[measured[a,h] for a in ("zero","identity","correct","shuffled_target") for h in H],
       "latent_anti_collapse_gate":False,"latent_feasibility_pass":latent,
       "actual_unchanged_original_native_generated_strict_correct":strict_generated,
       "actual_unchanged_original_native_generated_strict_reciprocal":paired,
       "full_GLM_gate":False,"model_promoted":False,"S21_TEST_unopened":True}
    dest.write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in report.items() if k not in ("strict","training")},indent=2,sort_keys=True))
if __name__=="__main__":main()
