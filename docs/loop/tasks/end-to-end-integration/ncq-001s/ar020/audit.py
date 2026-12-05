#!/usr/bin/env python3
"""Independent AR020 sparse-integer training replay and saved native provenance audit.
No model/serving updates. Reconstructs original labels and full integer weight trajectory.
"""
from pathlib import Path
import sys,json,hashlib,collections
SRC="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
D=32768
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
def sha(b):return hashlib.sha256(b).hexdigest()
def ix(name):
    h=14695981039346656037
    for b in name.encode("utf8"):
        h=((h^b)*1099511628211)&((1<<64)-1)
    return h&(D-1)
def clamp(x):return max(-12,min(12,x))
def add(features,name):
    id_=ix(name)
    features[id_]=min(8,features.get(id_,0)+1)
def source_question(ids):
    try:end=len(ids)-1-ids[::-1].index(33)
    except ValueError:return None
    try: start=len(ids[:end])-1-ids[:end][::-1].index(16)+1
    except ValueError:return None
    return (start,end) if 5<=start<end else None
def all_candidates(tokens,word_starts):
    boundary=source_question(tokens)
    if boundary is None:return []
    qstart,qend=boundary
    result=[]
    for pos in range(4,qstart):
        if tokens[pos] not in word_starts:continue
        prev=next((i for i in range(pos-1,3,-1) if tokens[i]==16),None)
        left=4 if prev is None else prev+1
        right=next((i for i in range(pos,qstart) if tokens[i]==16),qstart)
        if left>=right:continue
        sentence_rank=sum(t==16 for t in tokens[4:left])
        f={}
        add(f,"bias")
        add(f,f"sent_rank:{min(sentence_rank,7)}")
        add(f,f"to_end:{min(right-pos,16)}")
        add(f,f"from_start:{min(pos-left,16)}")
        add(f,f"source_bucket:{pos*8//qstart}")
        add(f,f"sentence_length_bucket:{min(right-left,32)//4}")
        if right-pos==1:add(f,"last_word_before_period")
        if pos==left:add(f,"first_word_in_sentence")
        for step in (-2,-1,1,2):
            j=pos+step
            if left<=j<right:add(f,f"local:{step}:{tokens[j]}")
        u=bi=tri=0
        for size in (1,2,3):
            if right-left<size or qend-qstart<size:continue
            for source in range(left,right-size+1):
                for query in range(qstart,qend-size+1):
                    if tokens[source:source+size]!=tokens[query:query+size]:continue
                    if size==1:u+=1
                    elif size==2:bi+=1
                    else:tri+=1
                    rel=clamp(pos-source)
                    qr=min(qend-query,16)
                    add(f,f"overlap:{size}:{rel}:{qr}")
                    add(f,f"overlap_dist:{size}:{rel}")
                    add(f,f"overlap_qpos:{size}:{qr}")
        add(f,f"match_uni_bucket:{min(u,12)}")
        add(f,f"match_bi_bucket:{min(bi,8)}")
        add(f,f"match_tri_bucket:{min(tri,6)}")
        result.append((pos,tokens[pos],tuple(sorted(f.items()))))
    return result
def score(w,c):
    return sum(w[i]*v for i,v in c[2])
def choose(w,cs):
    if not cs:return None
    return max(range(len(cs)),key=lambda i:(score(w,cs[i]),-i))
def two_best(w,cs,target):
    positives=[i for i,c in enumerate(cs) if c[1]==target]
    negatives=[i for i,c in enumerate(cs) if c[1]!=target]
    if not positives or not negatives:return None
    p=max(positives,key=lambda i:(score(w,cs[i]),-i))
    n=max(negatives,key=lambda i:(score(w,cs[i]),-i))
    return (max(0,64+score(w,cs[n])-score(w,cs[p])),p,n)
def train(dataset,swapped):
    w=[0]*D
    history=[]
    original=[r for r,_ in dataset if r["article"]<2]
    other={(r["panel"],r["article"],r["reverse"],r["swap"],r["side"]):r["target"] for r in original}
    assert len(other)==96
    for epoch in range(12):
        total=updates=missing=0
        for r,cs in dataset:
            if r["article"]>=2:continue
            target=(other[(r["panel"],r["article"],r["reverse"],r["swap"],1-r["side"])] if swapped else r["target"])
            out=two_best(w,cs,target)
            if out is None:missing+=1;continue
            loss,p,n=out
            total+=loss
            if loss>0:
                for key,value in cs[p][2]:w[key]=max(-512,min(512,w[key]+value))
                for key,value in cs[n][2]:w[key]=max(-512,min(512,w[key]-value))
                updates+=1
        history.append(dict(epoch=epoch+1,training_margin_loss=total,updates=updates,missing_positive=missing))
    return w,history
def weights_hash(w):
    return sha(b"".join(int(i).to_bytes(4,"little",signed=True) for i in w))
def audit():
    source=Path(sys.argv[1]).read_bytes()
    frozen_model=Path(sys.argv[2]).read_bytes()
    frozen_tokenizer=Path(sys.argv[3]).read_bytes()
    native=Path(sys.argv[4]).read_bytes()
    ordinary=Path(sys.argv[5]).read_bytes()
    output=Path(sys.argv[6])
    assert sha(source)==SRC
    assert sha(frozen_model)==MODEL
    assert sha(frozen_tokenizer)==TOK
    t=json.loads(frozen_tokenizer)
    words={v for k,v in t["model"]["vocab"].items() if k.startswith("Ġ")}
    input_rows=[json.loads(line) for line in source.splitlines()]
    source_rows=[r for r in input_rows if r["stage"]=="row"]
    assert len(source_rows)==192
    dataset=[]
    for r in source_rows:
        assert r["native_reference_fast_exact"] is True and r["writer_lag_exact"] is True
        assert r["original_native_correct"]==(r["native_greedy"]==r["target"])
        assert r["panel"] in PANELS and 0<=r["article"]<4
        assert r["target"] in words
        cs=all_candidates(r["tokens"],words)
        dataset.append((r,cs))
    assert collections.Counter(r["article"]<2 for r,_ in dataset)=={True:96,False:96}
    observed=[json.loads(line) for line in native.splitlines()]
    assert len(observed)==615
    seal=observed[0]
    assert seal["stage"]=="seal"
    assert seal["schema"]=="ar020/sparse-integer-relational-selector/1"
    assert seal["source_receipt_sha256"]==SRC
    assert seal["model_sha256"]==MODEL and seal["tokenizer_sha256"]==TOK
    assert seal["train_articles"]==[0,1] and seal["heldout_articles"]==[2,3]
    assert seal["panels"]==PANELS
    assert (seal["epochs"],seal["margin"],seal["features"],seal["learning_rate"],seal["max_abs_weight"])==(12,64,D,1,512)
    assert seal["no_source_address_training"] is True
    assert seal["no_original_model_weight_change"] is True and seal["S21_TEST_unopened"] is True
    train_seal=observed[1]
    assert train_seal["stage"]=="learned_seal"
    assert train_seal["heldout_outcomes_not_used_for_training"] is True
    w0=[0]*D
    w1,h1=train(dataset,False)
    w2,h2=train(dataset,True)
    assert weights_hash(w1)==train_seal["normal_weight_sha256"]
    assert weights_hash(w2)==train_seal["wrong_label_weight_sha256"]
    assert sum(x!=0 for x in w1)==train_seal["normal_nonzero_weights"]
    assert sum(x!=0 for x in w2)==train_seal["wrong_label_nonzero_weights"]
    assert h1==train_seal["normal_train_history"]
    assert h2==train_seal["wrong_label_train_history"]
    decision_rows=[r for r in observed if r["stage"]=="decision"]
    report_rows=[r["data"] for r in observed if r["stage"]=="panel"]
    assert len(decision_rows)==576 and len(report_rows)==36
    assert collections.Counter(r["stage"] for r in observed)=={"seal":1,"learned_seal":1,"decision":576,"panel":36,"summary":1}
    all_panels=[]
    heldout_identity_counts=collections.defaultdict(int)
    for arm,w in (("zero",w0),("learned",w1),("swapped_label",w2)):
        arm_decisions=[r for r in decision_rows if r["arm"]==arm]
        assert len(arm_decisions)==192
        for (source_row,cs),r in zip(dataset,arm_decisions):
            assert (r["panel"],r["article"],r["reverse"],r["swap"],r["side"],r["target"])==(
                source_row["panel"],source_row["article"],source_row["reverse"],source_row["swap"],source_row["side"],source_row["target"])
            assert r["prefix_sha256"]==source_row["prefix_sha256"]
            assert r["source_candidate_count"]==len(cs)
            pick=choose(w,cs)
            expected_token=source_row["native_greedy"] if pick is None else cs[pick][1]
            idx=None if pick is None else cs[pick][0]
            s=None if pick is None else score(w,cs[pick])
            cost=two_best(w,cs,source_row["target"])
            assert r["selected_token"]==expected_token
            assert r["selected_source_index"]==idx and r["score"]==s
            assert r["correct"]==(expected_token==source_row["target"])
            assert r["original_greedy"]==source_row["native_greedy"]
            assert r["original_correct"]==source_row["original_native_correct"]
            assert r["original_fixed_offset_output"]==source_row["candidate_token"]
            assert r["margin_loss"]==(cost[0] if cost is not None else None)
            assert r["frozen_native_receipt"] is True
            if arm=="learned" and source_row["article"]>=2 and r["correct"]:
                heldout_identity_counts[source_row["article"]]+=1
        for panel in PANELS:
            for split in ("train","strict"):
                subset=[r for r in arm_decisions if r["panel"]==panel and (r["article"]<2)==(split=="train")]
                assert len(subset)==16
                episodes=collections.defaultdict(dict)
                for r in subset:
                    episodes[(r["article"],r["reverse"],r["swap"])][r["side"]]=r["correct"]
                assert len(episodes)==8 and all(set(pair)=={0,1} for pair in episodes.values())
                obj=dict(arm=arm,panel=panel,split=split,n=len(subset),
                    correct=sum(r["correct"] for r in subset),
                    first_correct=sum(r["correct"] for r in subset if r["side"]==int(r["reverse"])),
                    second_correct=sum(r["correct"] for r in subset if r["side"]!=int(r["reverse"])),
                    reciprocal=sum(pair[0] and pair[1] for pair in episodes.values()),
                    episodes=len(episodes),
                    loss_sum=sum(r["margin_loss"] for r in subset if r["margin_loss"] is not None))
                assert obj in report_rows
                all_panels.append(obj)
    assert len(all_panels)==36
    totals={arm:sum(r["correct"] for r in all_panels if r["arm"]==arm and r["split"]=="strict") for arm in ("learned","zero","swapped_label")}
    hards=("variable_clause","passive_voice","two_hop_container","repeated_actor_distractors")
    second=all(next(r for r in all_panels if r["arm"]=="learned" and r["split"]=="strict" and r["panel"]==p)["second_correct"]>=1 for p in hards)
    hard_recip=sum(r["reciprocal"] for r in all_panels if r["arm"]=="learned" and r["split"]=="strict" and r["panel"]!="control")
    shared_ids=len(heldout_identity_counts)>=2
    basic=second and hard_recip>=2 and shared_ids and totals["learned"]>totals["zero"] and totals["learned"]>totals["swapped_label"]
    summary=observed[-1]
    assert summary["stage"]=="summary" and summary["train_examples"]==summary["strict_examples"]==96
    assert summary["strict_correct"]=={"learned":totals["learned"],"zero":totals["zero"],"wrong_label":totals["swapped_label"]}
    assert summary["hard_panels_all_second_success"]==second
    assert summary["hard_reciprocal_count"]==hard_recip
    assert summary["success_across_two_heldout_identities"]==shared_ids
    assert summary["basic_relational_gate_without_ordinary"]==basic
    assert summary["ordinary16_pending_evaluation"] is True
    assert summary["original_R4_model_unchanged"] is True and summary["no_checkpoint_promoted"] is True
    ordinaryrows=[json.loads(r) for r in ordinary.splitlines()]
    ordinaryrows=[r for r in ordinaryrows if r["stage"]=="row" and r["panel"]=="ordinary16"]
    assert len(ordinaryrows)==16
    ordinarystats={}
    for arm,w in (("zero",w0),("learned",w1),("swapped_label",w2)):
        all_fallback=True
        count=0
        for r in ordinaryrows:
            c=all_candidates(r["tokens"],words)
            assert not c
            pred=r["native_greedy"]
            all_fallback &= (pred==r["native_greedy"])
            count+=int(pred==r["target"])
        ordinarystats[arm]={"correct":count,"n":len(ordinaryrows),"fallback_all":all_fallback}
    assert all(z["fallback_all"] for z in ordinarystats.values())
    nondegrade=ordinarystats["learned"]["correct"]>=ordinarystats["zero"]["correct"]
    basic_full=basic and nondegrade
    strong=all(next(z for z in all_panels if z["arm"]=="learned" and z["split"]=="strict" and z["panel"]==p)["reciprocal"]>=4 for p in PANELS[1:])
    result={
      "schema":"ar020/independent-native-receipt-retraining-audit/1",
      "native_receipt_sha256":sha(native),"original_R4_receipt_sha256":SRC,"model_sha256":MODEL,"tokenizer_sha256":TOK,
      "all_192_source_panels_reconstructed":True,"all_three_train_arms_independently_replayed":True,
      "all_32768_integer_weights_rebuilt":True,"all_12_epoch_trajectories_identical":True,
      "all_576_candidate_decisions_verified":True,"all_36_panel_metrics_verified":True,
      "original_native_forward_independently_reimplemented":False,
      "training_uses_correct_BPE_identity_not_gold_source_position":True,
      "fixed_features_are_human_designed":True,
      "strict_accuracy":totals,"normal_weight_sha256":weights_hash(w1),
      "negative_weight_sha256":weights_hash(w2),"ordinary16":ordinarystats,
      "ordinary16_nondegradation":nondegrade,
      "strict_hard_second_success":second,"strict_hard_reciprocal":hard_recip,
      "basic_research_gate":basic_full,"strong_research_gate":strong,
      "panel_results":all_panels,"R4_model_promoted":False,"R4_end_to_end_semantics_qualified":False,
    }
    output.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k!="panel_results"},indent=2,sort_keys=True))
if __name__=="__main__":audit()
