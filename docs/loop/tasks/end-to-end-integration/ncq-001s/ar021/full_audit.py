#!/usr/bin/env python3
"""AR021 independently reconstruct physical original Q/K features, S3 Q15 quaternion
products, two complete integer learning arms, all original decisions and panel scores.
Uses original native read-only per-token Q/K; does not duplicate butterfly forward.
"""
import sys,json,hashlib,collections
from pathlib import Path
spec=Path(__file__)
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
DATA="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
STATE_SHA="b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198"
NATIVE_SHA="f61c6e4f9c2704386bb515e9fa87ef42f6e7405ac1f4b077fc29ed8fe50541b3"
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
def sha(b):return hashlib.sha256(b).hexdigest()
def i32(v):return max(-(2**31),min((2**31)-1,v))
def pack(v):return b"".join(int(x).to_bytes(4,"little",signed=True) for x in v)
def scl(v):return (v+512)//1024 if v>=0 else -((-v+512)//1024)
def quat(a,b):
    aa=a; bb=[b[0],-b[1],-b[2],-b[3]]
    vals=[aa[0]*bb[0]-aa[1]*bb[1]-aa[2]*bb[2]-aa[3]*bb[3],
        aa[0]*bb[1]+aa[1]*bb[0]+aa[2]*bb[3]-aa[3]*bb[2],
        aa[0]*bb[2]-aa[1]*bb[3]+aa[2]*bb[0]+aa[3]*bb[1],
        aa[0]*bb[3]+aa[1]*bb[2]-aa[2]*bb[1]+aa[3]*bb[0]]
    return [max(-(1<<22),min(1<<22,(v+(1<<14))>>15)) for v in vals]
def feats(qf,qs,key):
    assert len(qf)==len(qs)==len(key)==64
    f=[0]*320
    for j in range(64):
        f[j]=scl(key[j])
        f[64+j]=scl(qf[j])
        f[128+j]=scl(qs[j])
        f[256+j]=scl(i32(qf[j]-qs[j]))
    for k in range(16):
        q=quat(qf[k*4:k*4+4],key[k*4:k*4+4])
        for j in range(4):f[192+4*k+j]=scl(q[j])
    return f
def score(w,c):return sum(a*b for a,b in zip(w,c[2]))
def select(w,cs):
    if not cs:return None
    return max(range(len(cs)),key=lambda i:(score(w,cs[i]),-i))
def margin(w,cs,target):
    pos=[i for i,c in enumerate(cs) if c[1]==target]
    neg=[i for i,c in enumerate(cs) if c[1]!=target]
    if not pos or not neg:return None
    p=max(pos,key=lambda i:(score(w,cs[i]),-i))
    n=max(neg,key=lambda i:(score(w,cs[i]),-i))
    return (max(0,64+score(w,cs[n])-score(w,cs[p])),p,n)
def training(rows,wrong):
    w=[0]*320
    pairs={(r["panel"],r["article"],r["reverse"],r["swap"],r["side"]):r["target"] for r,cs in rows if r["article"]<2}
    assert len(pairs)==96
    hist=[]
    for epoch in range(12):
        total=updates=missing=0
        for r,cs in rows:
            if r["article"]>=2:continue
            target=(pairs[(r["panel"],r["article"],r["reverse"],r["swap"],1-r["side"])] if wrong else r["target"])
            result=margin(w,cs,target)
            if result is None:missing+=1;continue
            loss,p,n=result;total+=loss
            if loss>0:
                w=[max(-512,min(512,w[j]+cs[p][2][j]-cs[n][2][j])) for j in range(320)]
                updates+=1
        hist.append(dict(epoch=epoch+1,training_loss=total,updates=updates,missing_positive=missing))
    return w,hist
def run():
    source=Path(sys.argv[1]).read_bytes()
    state=Path(sys.argv[2]).read_bytes()
    native=Path(sys.argv[3]).read_bytes()
    model=Path(sys.argv[4]).read_bytes()
    tokenizer=Path(sys.argv[5]).read_bytes()
    output=Path(sys.argv[6])
    assert sha(source)==DATA and sha(state)==STATE_SHA and sha(native)==NATIVE_SHA
    assert sha(model)==MODEL and sha(tokenizer)==TOK
    vocabulary=json.loads(tokenizer)["model"]["vocab"]
    word_start={id_ for token,id_ in vocabulary.items() if token.startswith("Ġ")}
    originals=[json.loads(s) for s in source.splitlines()]
    native_rows=[r for r in originals if r["stage"]=="row"]
    assert len(native_rows)==192
    states=[json.loads(s) for s in state.splitlines()]
    observed=[json.loads(s) for s in native.splitlines()]
    assert len(states)==194 and len(observed)==615
    assert states[0]["stage"]=="seal" and states[-1]["stage"]=="summary"
    assert states[0]["schema"]=="ar021/read-only-original-native-QK-state/1"
    assert states[-1]["native_prefixes"]==192 and states[-1]["original_input_steps"]==8208
    assert states[-1]["original_model_unchanged"] is True
    assert states[-1]["S21_TEST_unopened"] is True
    assert observed[0]["schema"]=="ar021/original-native-S3-diagonal-relation/1"
    assert observed[0]["train_articles"]==[0,1] and observed[0]["heldout_articles"]==[2,3]
    assert observed[0]["epochs"]==12 and observed[0]["dimension"]==320
    assert observed[0]["no_original_model_update"] is True
    rows=[]
    state_rows=states[1:-1]
    assert len(state_rows)==192
    matched_features=0
    total_candidates=0
    for r,x in zip(native_rows,state_rows):
        assert x["stage"]=="state"
        ident=("panel","article","reverse","swap","side")
        assert tuple(r[k] for k in ident)==tuple(x[k] for k in ident)
        assert (r["prefix_sha256"],r["target"],r["native_greedy"],r["candidate_token"])==(
            x["prefix_sha256"],x["target"],x["greedy"],x["original_fixed_copy"])
        assert x["native_reference_prepared_exact"] is True and x["native_writer_key_previous_step_exact"] is True
        tokens=r["tokens"]
        q=x["q_trace"]
        k=x["writer_key_trace"]
        steps=x["physical_steps"]
        physical_tokens=x["physical_tokens"]
        keys=x["physical_keys"]
        assert len(q)==len(k)==len(tokens)
        assert len(keys)==len(physical_tokens)==len(steps)
        assert steps==list(range(1,len(tokens)))
        assert physical_tokens==tokens[1:]
        assert keys==k[:-1]
        question_end=max(i for i,t in enumerate(tokens) if t==33)
        question_start=max(i for i in range(question_end) if tokens[i]==16)+1
        candidates=[]
        for phys_step,tid,key in zip(steps,physical_tokens,keys):
            if phys_step>=question_start or phys_step<4 or tid not in word_start:continue
            f=feats(q[-1],q[phys_step],key)
            i=len(candidates)
            assert phys_step==x["candidate_steps"][i]
            assert tid==x["candidate_tokens"][i]
            assert sha(pack(f))==x["candidate_features_sha256"][i]
            matched_features+=1
            candidates.append((phys_step,tid,f))
        assert len(candidates)==len(x["candidate_steps"])
        total_candidates+=len(candidates)
        rows.append((r,candidates))
    weights=observed[1]
    assert weights["stage"]=="learning_seal"
    w1,h1=training(rows,False)
    w2,h2=training(rows,True)
    assert w1==weights["normal_weights"] and w2==weights["wrong_weights"]
    assert sha(pack(w1))==weights["normal_sha256"]
    assert sha(pack(w2))==weights["wrong_sha256"]
    assert h1==weights["normal_training"] and h2==weights["wrong_training"]
    predictions=[r for r in observed if r["stage"]=="decision"]
    assert len(predictions)==576
    for arm,w in (("zero",[0]*320),("learned",w1),("swapped_label",w2)):
        these=[r for r in predictions if r["arm"]==arm]
        assert len(these)==192
        for (source_row,cs),p in zip(rows,these):
            assert p["stage"]=="decision"
            assert tuple(p[k] for k in ("panel","article","reverse","swap","side"))==tuple(source_row[k] for k in ("panel","article","reverse","swap","side"))
            assert p["prefix_sha256"]==source_row["prefix_sha256"]
            assert p["target"]==source_row["target"]
            assert p["candidate_count"]==len(cs)
            choice=select(w,cs)
            selected=source_row["native_greedy"] if choice is None else cs[choice][1]
            assert p["selected_token"]==selected
            assert p["selected_step"]==(None if choice is None else cs[choice][0])
            assert p["selected_score"]==(None if choice is None else score(w,cs[choice]))
            assert p["correct"]==(selected==p["target"])
            loss=margin(w,cs,p["target"])
            assert p["margin_loss"]==(None if loss is None else loss[0])
    counts=[r for r in observed if r["stage"]=="panel"]
    assert len(counts)==36
    recalc=[]
    for arm,w in (("zero",[0]*320),("learned",w1),("swapped_label",w2)):
        for panel in PANELS:
            for split in ("train","strict"):
                group=[(r,cs) for r,cs in rows if r["panel"]==panel and (r["article"]<2)==(split=="train")]
                assert len(group)==16
                episodes=collections.defaultdict(dict)
                correct=first=second=loss_sum=0
                for r,cs in group:
                    best=select(w,cs)
                    predicted=r["native_greedy"] if best is None else cs[best][1]
                    hit=predicted==r["target"]
                    correct+=hit
                    first+=hit and r["side"]==int(r["reverse"])
                    second+=hit and r["side"]!=int(r["reverse"])
                    episodes[(r["article"],r["reverse"],r["swap"])][r["side"]]=hit
                    ml=margin(w,cs,r["target"])
                    if ml is not None:loss_sum+=ml[0]
                assert len(episodes)==8
                record=dict(stage="panel",arm=arm,panel=panel,split=split,n=len(group),
                            correct=correct,first_correct=first,second_correct=second,
                            reciprocal=sum(pair.get(0,False) and pair.get(1,False) for pair in episodes.values()),
                            loss_sum=loss_sum)
                assert record in counts
                recalc.append(record)
    totals={arm:sum(x["correct"] for x in recalc if x["arm"]==arm and x["split"]=="strict") for arm in ("zero","learned","swapped_label")}
    assert totals==observed[-1]["strict_accuracy"]
    assert totals=={"zero":0,"learned":38,"swapped_label":48}
    result=dict(schema="ar021/independent-native-QK-geometric-training-audit/1",
                input_sha256=DATA,original_model_sha256=MODEL,original_tokenizer_sha256=TOK,
                original_native_state_receipt_sha256=STATE_SHA,original_learning_receipt_sha256=NATIVE_SHA,
                all_192_original_QK_token_streams_verified_against_original_BPE=True,
                all_physical_writer_previous_step_lag_verified=True,
                all_native_320D_candidate_features_independently_reconstructed=True,
                native_candidate_feature_vectors=matched_features,
                all_12_training_epochs_independently_recomputed_for_both_arms=True,
                all_320_integer_weights_identical=True,
                normal_weight_sha256=sha(pack(w1)),wrong_label_weight_sha256=sha(pack(w2)),
                all_576_decisions_recomputed=True,all_36_panel_metrics_recomputed=True,
                full_original_butterfly_forward_independently_implemented=False,
                heldout_correct=totals,basic_source_binding_gate=False,
                original_native_model_updated=False,model_promoted=False)
    output.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
    print(json.dumps(result,sort_keys=True,indent=2))
if __name__=="__main__":run()
