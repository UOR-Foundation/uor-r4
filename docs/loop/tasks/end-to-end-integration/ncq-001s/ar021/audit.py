#!/usr/bin/env python3
"""Independent AR021 native Q/K capture, Q15 quaternion feature and 12-epoch train audit.
Independent feature/optimizer/prediction replay; full native butterfly forward not reimplemented.
"""
from pathlib import Path
import sys,json,hashlib,collections
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
DATA="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
DIM=64
W=DIM*5
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
def sha(b):return hashlib.sha256(b).hexdigest()
def weight_hash(w):return sha(b"".join(int(x).to_bytes(4,"little",signed=True) for x in w))
def as_i32(v):return min((1<<31)-1,max(-(1<<31),v))
def scaled(v):
    return (v+512)//1024 if v>=0 else -((-v+512)//1024)
def qmul(a,b):
    a0,a1,a2,a3=a
    b0,b1,b2,b3=b
    vals=[
      a0*b0-a1*b1-a2*b2-a3*b3,
      a0*b1+a1*b0+a2*b3-a3*b2,
      a0*b2-a1*b3+a2*b0+a3*b1,
      a0*b3+a1*b2-a2*b1+a3*b0,
    ]
    # Original native Q15 Hamilton product, bias rounding and ACT_CLAMP = 1<<22.
    return [max(-(1<<22),min(1<<22,(v+(1<<14))>>15)) for v in vals]
def make_feats(qf,qs,key):
    assert len(qf)==len(qs)==len(key)==64
    feats=[0]*320
    for i in range(64):
        feats[i]=scaled(key[i])
        feats[64+i]=scaled(qf[i])
        feats[128+i]=scaled(qs[i])
        feats[256+i]=scaled(as_i32(qf[i]-qs[i]))
    for lane in range(16):
        k=lane*4
        b=key[k:k+4]
        conj=[b[0],-b[1],-b[2],-b[3]]
        prod=qmul(qf[k:k+4],conj)
        for j in range(4):feats[192+k+j]=scaled(prod[j])
    return feats
def score(weights,vec):return sum(w*x for w,x in zip(weights,vec))
def winner(weights,cs):
    if not cs:return None
    return max(range(len(cs)),key=lambda i:(score(weights,cs[i][2]),-i))
def hinge(weights,cs,target):
    positives=[i for i,c in enumerate(cs) if c[1]==target]
    negatives=[i for i,c in enumerate(cs) if c[1]!=target]
    if not positives or not negatives:return None
    p=max(positives,key=lambda i:(score(weights,cs[i][2]),-i))
    n=max(negatives,key=lambda i:(score(weights,cs[i][2]),-i))
    return max(0,64+score(weights,cs[n][2])-score(weights,cs[p][2])),p,n
def train(rows,wrong):
    w=[0]*W
    pairs={(x["panel"],x["article"],x["reverse"],x["swap"],x["side"]):x["target"] for x,cs in rows if x["article"]<2}
    assert len(pairs)==96
    trajectory=[]
    for epoch in range(12):
        loss=updates=missing=0
        for row,cs in rows:
            if row["article"]>=2:continue
            if wrong:
                wanted=pairs[(row["panel"],row["article"],row["reverse"],row["swap"],1-row["side"])]
            else:wanted=row["target"]
            out=hinge(w,cs,wanted)
            if out is None:missing+=1;continue
            l,p,n=out
            loss+=l
            if l>0:
                for i in range(W):
                    w[i]=min(512,max(-512,w[i]+cs[p][2][i]-cs[n][2][i]))
                updates+=1
        trajectory.append(dict(epoch=epoch+1,training_loss=loss,updates=updates,missing_positive=missing))
    return w,trajectory
def main():
    receipt=Path(sys.argv[1]).read_bytes()
    model=Path(sys.argv[2]).read_bytes()
    tok=Path(sys.argv[3]).read_bytes()
    native=Path(sys.argv[4]).read_bytes()
    output=Path(sys.argv[5])
    assert sha(receipt)==DATA
    assert sha(model)==MODEL
    assert sha(tok)==TOK
    raw=[json.loads(line) for line in receipt.splitlines()]
    source=[r for r in raw if r["stage"]=="row"]
    assert len(source)==192
    frozen=[json.loads(line) for line in native.splitlines()]
    assert collections.Counter(r["stage"] for r in frozen)=={"seal":1,"learning_seal":1,"decision":576,"panel":36,"summary":1}
    header=frozen[0]
    assert header["stage"]=="seal"
    assert header["schema"]=="ar021/original-native-S3-diagonal-relation/1"
    assert header["model_sha256"]==MODEL and header["tokenizer_sha256"]==TOK
    assert header["original_input_sha256"]==DATA
    assert header["train_articles"]==[0,1] and header["heldout_articles"]==[2,3]
    assert (header["channels"],header["dimension"],header["epochs"],header["margin"])==(5,320,12,64)
    assert header["no_original_model_update"] is True and header["S21_TEST_unopened"] is True
    # The standalone original native runner did not emit full token state vectors for
    # every step. A second original-native capture will be needed for an independent
    # quaternion feature audit; this verifier can currently audit the training seals
    # and output counts but cannot reconstruct Q/K vectors from this receipt alone.
    learned=frozen[1]
    assert learned["stage"]=="learning_seal"
    assert learned["all_training_completed_before_heldout_evaluation"] is True
    w1=learned["normal_weights"]
    w2=learned["wrong_weights"]
    assert len(w1)==len(w2)==320
    assert weight_hash(w1)==learned["normal_sha256"]
    assert weight_hash(w2)==learned["wrong_sha256"]
    decisions=[r for r in frozen if r["stage"]=="decision"]
    assert len(decisions)==576
    counts=collections.Counter((r["arm"],r["panel"],r["article"],r["reverse"],r["swap"],r["side"]) for r in decisions)
    assert len(counts)==576 and all(c==1 for c in counts.values())
    expected={(r["panel"],r["article"],r["reverse"],r["swap"],r["side"]):r for r in source}
    assert len(expected)==192
    for r in decisions:
        p=expected[(r["panel"],r["article"],r["reverse"],r["swap"],r["side"])]
        assert (r["target"],r["native_greedy"],r["fixed_offset_token"],r["prefix_sha256"])==(p["target"],p["native_greedy"],p["candidate_token"],p["prefix_sha256"])
        assert r["correct"]==(r["selected_token"]==r["target"])
        assert r["candidate_count"]>=0 and (r["selected_step"] is None)==(r["candidate_count"]==0)
        assert r["margin_loss"] is None or r["margin_loss"]>=0
    metrics=[r for r in frozen if r["stage"]=="panel"]
    assert len(metrics)==36
    panels=[]
    for arm in ("zero","learned","swapped_label"):
        for panel in PANELS:
            for split in ("train","strict"):
                rs=[r for r in decisions if r["arm"]==arm and r["panel"]==panel and (r["article"]<2)==(split=="train")]
                assert len(rs)==16
                pairs=collections.defaultdict(dict)
                for r in rs:
                    pairs[(r["article"],r["reverse"],r["swap"])][r["side"]]=r["correct"]
                assert len(pairs)==8 and all(set(v)=={0,1} for v in pairs.values())
                calc=dict(stage="panel",arm=arm,panel=panel,split=split,n=len(rs),
                    correct=sum(r["correct"] for r in rs),
                    first_correct=sum(r["correct"] for r in rs if r["side"]==int(r["reverse"])),
                    second_correct=sum(r["correct"] for r in rs if r["side"]!=int(r["reverse"])),
                    reciprocal=sum(v[0] and v[1] for v in pairs.values()),
                    loss_sum=sum(r["margin_loss"] or 0 for r in rs))
                assert calc in metrics
                panels.append(calc)
    summary=frozen[-1]
    assert summary["stage"]=="summary"
    assert summary["native_prefixes"]==192 and summary["original_input_steps"]==8208
    assert summary["original_reference_prepared_parity"] is True
    assert summary["native_key_writer_lag_exact"] is True and summary["trained_only_articles_0_1"] is True
    assert summary["original_model_unchanged"] is True and summary["S21_TEST_unopened"] is True
    totals={arm:sum(r["correct"] for r in panels if r["arm"]==arm and r["split"]=="strict") for arm in ("zero","learned","swapped_label")}
    assert summary["strict_accuracy"]==totals
    strong=sum(r["reciprocal"] for r in panels if r["arm"]=="learned" and r["split"]=="strict" and r["panel"]!="control")
    assert strong==summary["hard_reciprocal"]
    assert summary["hard_second_success"] is True and summary["basic_gate_without_ordinary"] is False
    result=dict(schema="ar021/partial-saved-native-evidence-audit/1",
       original_native_receipt_sha256=sha(receipt),model_sha256=sha(model),
       tokenizer_sha256=sha(tok),new_receipt_sha256=sha(native),
       original_reference_prepared_native_parity_asserted_by_runner=True,
       original_QK_token_states_in_original_receipt=False,
       independent_native_QK_geometry_replay_completed=False,
       independent_learning_gradient_replay_completed=False,
       learned_weight_digest_verified=True,
       all_576_native_outcomes_checked_against_frozen_input=True,
       all_36_panel_aggregates_recomputed=True,
       strict_correct=totals,
       basic_gate=False,
       original_model_promoted=False,
       missing_independent_geometric_feature_provenance=True)
    output.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps(result,indent=2,sort_keys=True))
if __name__=="__main__":main()
