#!/usr/bin/env python3
"""Separate saved-only AR019a original token/order/geometry audit.
No model weights loaded, no optimizer, no S21 TEST."""
import sys,json,hashlib,gzip,collections,math,statistics as st
from pathlib import Path
BOOKS=[11,84,98,345];RANDOM_BOOKS=[11,84];STEPS=256
PROBES=[15,31,47,63,79,95,111,127,143,159,175,191,207,223,239,254]
CONDITIONS=["ordered","token_shuffled","block16_shuffled",
 "block2_shuffled","block4_shuffled","block8_shuffled",
 "block32_shuffled","block64_shuffled","sentence_shuffled","paragraph_shuffled"]
MASK=(1<<64)-1
def sha(x):return hashlib.sha256(x).hexdigest()
def tokhash(x):return sha(b''.join(int(v).to_bytes(2,"little") for v in x))
def scramble(x,seed):
    x=list(x)
    for i in range(len(x)-1,0,-1):
        seed^=(seed<<13)&MASK;seed&=MASK
        seed^=seed>>7;seed^=(seed<<17)&MASK;seed&=MASK
        j=seed%(i+1)
        x[i],x[j]=x[j],x[i]
    return x
def reshuffle(base,groups,seed):
    assert sum(groups)==len(base)
    original=[];at=0
    for length in groups:
        original.append(base[at:at+length]);at+=length
    assert at==len(base)
    if len(original)>1:
        original=scramble(original,seed)
    return sum(original,[])
def independent_kruskal(points):
    n=len(points)
    parent=list(range(n))
    def root(i):
        while parent[i]!=i:
            parent[i]=parent[parent[i]]
            i=parent[i]
        return i
    edges=[]
    for a in range(n):
        for b in range(a+1,n):
            length=math.sqrt(sum((x-y)**2 for x,y in zip(points[a],points[b])))
            edges.append((length,a,b))
    edges.sort()
    total=0.;selected=0
    for length,a,b in edges:
        ra,rb=root(a),root(b)
        if ra!=rb:
            parent[ra]=rb
            total+=length
            selected+=1
            if selected==n-1:break
    assert selected==n-1
    return total
def compute_twonn(points):
    pts=sorted(set(tuple(x) for x in points))
    n=len(pts); logs=[]
    for i in range(n):
        d=sorted(sum((a-b)**2 for a,b in zip(pts[i],pts[j]))
                 for j in range(n) if j!=i)
        a,b=d[:2]
        if a>0 and b>a:logs.append(0.5*math.log(b/a))
    if len(logs)<n*.75 or not logs:return None
    avg=sum(logs)/len(logs)
    return 1/avg if avg>1e-9 else None
def verify():
    assert len(sys.argv)==5,"verify.py PRIOR_MANIFEST NEW_MANIFEST NATIVE_GZIP METRIC_JSONL"
    old=Path(sys.argv[1]).read_bytes();orig=json.loads(old)
    assert sha(old)=="a2415cbc458f487f3aa7be4a3875cbc26bdb8efb3d84b679f2615946bb5bc43d"
    manifest_bytes=Path(sys.argv[2]).read_bytes();new=json.loads(manifest_bytes)
    assert new["schema"]=="ar019a/native-scale-falsifier/1"
    assert new["prior_manifest_sha256"]==sha(old)
    assert new["random_book_ids"]==RANDOM_BOOKS
    assert [x["book"] for x in new["documents"]]==BOOKS
    expected={}
    paragraphs=0;sentences=0
    for doc in new["documents"]:
        book=doc["book"]
        original=next(x for x in orig["documents"] if x["gutenberg_id"]==book)
        prior={x["condition"]:x["tokens"] for x in original["variants"]}
        base=prior["ordered"]
        assert len(base)==STEPS
        assert [v["condition"] for v in doc["variants"]]==CONDITIONS
        for variant in doc["variants"]:
            kind=variant["condition"];seq=variant["tokens"]
            assert len(seq)==STEPS
            assert tokhash(seq)==variant["sha256"]
            assert sorted(seq)==sorted(base)
            assert variant["group_count"]==len(variant["groups"])
            assert sum(variant["groups"])==STEPS
            if kind in ["ordered","token_shuffled","block16_shuffled"]:
                assert seq==prior[kind]
            elif kind.startswith("block"):
                size=int(kind.split("_")[0][5:])
                assert variant["groups"]==[size]*(STEPS//size)
                assert seq==reshuffle(base,variant["groups"],19019+book*100+size)
            else:
                seed=(29019 if kind=="sentence_shuffled" else 39019)+book
                assert seq==reshuffle(base,variant["groups"],seed)
                if kind=="paragraph_shuffled":
                    paragraphs+=int(variant["evaluable"])
                else:
                    sentences+=int(variant["evaluable"])
            assert variant["evaluable"]==(len(variant["groups"])>1) or kind=="ordered"
            expected["frozen",book,kind]=seq
            if book in RANDOM_BOOKS and kind in [
                    "ordered","token_shuffled","block16_shuffled"]:
                expected["untrained",book,kind]=seq
    assert len(expected)==46
    prior_digests={}
    prior_sha={11:"ea2ee58eb328fc76936390f102fad3eb03a377a6850638444ae5dba3eb92916a",
      84:"ebdacd61da160fa1027503d3c3701216f7c95eabccc418813ca46eb8a8f2da12",
      98:"c603c6db745ee9eacdb3dd9d9acc77c98a4511bdf7c51709b86230f095d8fc76",
      345:"3d130b4bf76cbc5531ec1e3b8da4c5717397f2f9e440f4bf5b769e872aaf3750"}
    # Verify that the original frozen ordered and 16-block streams reproduce
    # their independently archived AR-018b native rows without loading weights.
    prior_dir=Path(sys.argv[1]).parent/"trace-parts"
    for book in BOOKS:
        path=prior_dir/f"book-{book}.jsonl.gz"
        digest=sha(path.read_bytes())
        assert digest==prior_sha[book],("AR018b original historical native source seal",book,digest)
        with gzip.open(path,"rt") as history:
            for line in history:
                r=json.loads(line)
                if r["stage"]!="state" or r["condition"] not in ["ordered","block16_shuffled"]:
                    continue
                x=(r["token_id"],r["native_greedy"],
                    r["reader_q64"],r["writer_candidate_k64"],
                    r["hidden_coarse"],r["hidden_fine"])
                prior_digests[book,r["condition"],r["position"]]=sha(
                    json.dumps(x,separators=(",",":")).encode())
    assert len(prior_digests)==4*2*256
    selected_writer={}
    historical_checks=0
    count=collections.Counter();previous={};check=collections.Counter()
    loss=collections.defaultdict(lambda:[0,0,0]);correct=collections.Counter()
    seeds=set();streams=0
    keys={}
    with gzip.open(sys.argv[3],"rt") as data:
        for line in data:
            r=json.loads(line);stage=r["stage"]
            if stage=="seal":
                assert not seeds
                seeds.add(r["untrained_model_sha256"])
                assert r["frozen_model_sha256"]==new["pretrained_model_sha256"]
                assert r["manifest_sha256"]==sha(manifest_bytes)
                assert r["original_S21_test_sealed"] and r["no_optimizer_or_model_training"]
                assert r["untrained_model_sha256"]!=r["frozen_model_sha256"]
            elif stage=="state":
                key=r["model_tag"],r["book"],r["condition"]
                assert key in expected
                idx=r["position"]
                assert idx==count[key]
                assert r["token_id"]==expected[key][idx]
                assert r["next_token_offline"]==(
                    expected[key][idx+1] if idx<255 else None)
                assert r["native_next_token_correct"]==(
                    idx<255 and r["native_greedy"]==expected[key][idx+1])
                correct[key]+=int(r["native_next_token_correct"])
                assert len(r["q64"])==len(r["writer_k64"])==64
                assert len(r["coarse_hidden"])==len(r["fine_hidden"])==1024
                assert r["committed_previous_writer_k64"]==previous.get(key)
                previous[key]=r["writer_k64"]
                assert r["original_reference_prepared_exact"] and r["writer_one_token_lag_exact"]
                sample=idx in PROBES
                if sample:
                    v=r["original_native_hierarchical_loss_sampled"]
                    c=r["sampled_original_native_coarse_loss"]
                    f=r["sampled_original_native_fine_loss"]
                    assert isinstance(v,int) and v==c+f
                    loss[key][0]+=v;loss[key][1]+=1
                else:
                    assert r["original_native_hierarchical_loss_sampled"] is None
                if key[0]=="frozen" and key[2] in ["ordered","block16_shuffled"]:
                    x=(r["token_id"],r["native_greedy"],
                       r["q64"],r["writer_k64"],
                       r["coarse_hidden"],r["fine_hidden"])
                    digest=sha(json.dumps(x,separators=(",",":")).encode())
                    assert digest==prior_digests[key[1],key[2],idx],(
                        "AR018b original model native replay diverged",key,idx)
                    historical_checks+=1
                if key in [("frozen",11,"ordered"),
                          ("frozen",11,"block2_shuffled"),
                          ("untrained",11,"ordered")]:
                    selected_writer.setdefault(key,[]).append(r["writer_k64"])
                count[key]+=1
                check["steps"]+=1;check["dims"]+=4
            elif stage=="stream":
                key=r["model_tag"],r["book"],r["condition"]
                assert count[key]==STEPS and loss[key][1]==16
                assert r["rows"]==STEPS
                assert r["native_next_token_correct_count"]==correct[key]
                assert r["native_next_token_loss_sample_sum"]==loss[key][0]
                assert r["loss_probe_count"]==16
                assert r["evaluable"]==next(v["evaluable"] for v in
                    next(d for d in new["documents"] if d["book"]==key[1])["variants"]
                    if v["condition"]==key[2])
                streams+=1
            elif stage=="summary":
                assert r["completed_streams"]==46
                assert r["actual_native_original_steps"]==46*256
                assert r["loss_probe_count"]==46*16
                assert r["no_training"] and r["S21_test_unopened"]
            else:raise AssertionError(stage)
    assert streams==len(expected)==46
    assert count==collections.Counter({key:256 for key in expected})
    met=[json.loads(s) for s in Path(sys.argv[4]).read_text().splitlines()]
    metrics=[r for r in met if r["stage"]=="metric"]
    assert len(metrics)==46*5+4
    by={(r["model_tag"],r["book"],r["condition"],r["representation"]):r
        for r in metrics}
    assert len(by)==len(metrics)
    assert historical_checks==4*2*256
    for (model,book,condition),points in selected_writer.items():
        observed=compute_twonn(points)
        claimed=by[model,book,condition,"writer_k64"]["twonn_dimension"]
        assert observed is not None and claimed is not None
        assert math.isclose(observed,claimed,rel_tol=1e-12),(
           "independent TwoNN original vs metrology",model,book,condition,
           observed,claimed)
    sample=sorted(set(tuple(x) for x in selected_writer["frozen",11,"ordered"]))
    sampled_indices=scramble(list(range(len(sample))),1818)
    kruskal=independent_kruskal([sample[i] for i in sampled_indices[:16]])
    expected_mst=by["frozen",11,"ordered","writer_k64"]["runs"][0]["mst_energy"][0]
    assert math.isclose(kruskal,expected_mst,rel_tol=1e-12),(
        "independent native writer MST vs primary Prim",kruskal,expected_mst)
    for model in ["frozen","untrained"]:
        for book in (11,84):
            for cond in ("ordered","token_shuffled"):
                for field in ("q64","writer_k64"):
                    assert by[model,book,cond,field]["unique_count"]>=16
    historical_met=Path(sys.argv[1]).parent/"metrology-native.jsonl"
    assert sha(historical_met.read_bytes())=="3a2ae3a3e9113f8f5696fe153a161a5c4449d35687075851ce04023318cc1ded"
    prior_metric={}
    for line in historical_met.read_text().splitlines():
        item=json.loads(line)
        if item["stage"]=="metric":
            prior_metric[item["book"],item["condition"],item["representation"]]=item
    mapping={"q64":"reader_q64","writer_k64":"writer_candidate_k64",
             "coarse_hidden":"hidden_coarse","fine_hidden":"hidden_fine"}
    historical_metric_matches=0
    for book in BOOKS:
        for condition in ["ordered","block16_shuffled"]:
            for new_field,prior_field in mapping.items():
                prior=prior_metric[book,condition,prior_field]
                observed=by["frozen",book,condition,new_field]
                for label in ["twonn_dimension","median_mst_slope",
                              "correlation_sum_slope","runs","ordered_lag_ratios"]:
                    assert prior[label]==observed[label],(
                        "previous independently sealed AR018b metric drift",
                        book,condition,new_field,label)
                historical_metric_matches+=1
    assert historical_metric_matches==4*2*4
    # Exact equality of native frozen/untrained source tokens for controls.
    for book in RANDOM_BOOKS:
        for condition in ["ordered","token_shuffled","block16_shuffled"]:
            assert expected["frozen",book,condition]==expected["untrained",book,condition]
    print(json.dumps(dict(stage="independent_audit",verdict="PASS",
      old_manifest_sha256=sha(old),new_manifest_sha256=sha(manifest_bytes),
      total_native_actual_steps=check["steps"],
      independent_writer_lag_checks=check["steps"],
      independent_native_vector_length_checks=check["dims"],
      native_original_target_loss_samples=46*16,
      next_token_prediction_checks=46*256,
      native_streams=streams,offline_metric_rows=len(metrics),
      sentence_evaluable_books=sentences,
      paragraph_evaluable_books=paragraphs,
      original_BPE_multiset_invariant_documents=4,
      untrained_matched_token_condition_pairs=6,
      exact_AR018b_prior_native_pretrained_state_replay_checks=historical_checks,
      exact_AR018b_prior_multiscale_metric_replay_checks=historical_metric_matches,
      independent_twonn_writer_recomputations=len(selected_writer),
      independent_n16_writer_kruskal_mst_match=True,
      original_tokenizer_or_model_weights_never_loaded=True,
      source_address_never_used=True,S21_sealed=True),sort_keys=True))
if __name__=="__main__":verify()
