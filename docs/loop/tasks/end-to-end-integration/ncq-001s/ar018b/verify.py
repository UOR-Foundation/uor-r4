#!/usr/bin/env python3
"""AR018b independent saved-only source, corpus/control and low-n MST audit.
Uses standard Python, never original model weights or runtime toolchain."""
import collections,gzip,hashlib,json,math,pathlib,sys
BOOKS=[11,84,98,345,1342,1661,1952,2701]
FIELDS=["input_embedding","last_layer_carry","hidden_coarse","hidden_fine",
 "reader_q64","writer_candidate_k64","lexical_coarse64"]
MASK=(1<<64)-1
def sha(b):return hashlib.sha256(b).hexdigest()
def permute(items,seed):
    v=list(items)
    for ix in range(len(v)-1,0,-1):
        seed^=(seed<<13)&MASK;seed&=MASK
        seed^=seed>>7
        seed^=(seed<<17)&MASK;seed&=MASK
        j=seed%(ix+1)
        v[ix],v[j]=v[j],v[ix]
    return v
def token_sha(t):return sha(b''.join(int(x).to_bytes(2,'little') for x in t))
def kruskal_energy(points):
    n=len(points);parent=list(range(n))
    def find(i):
        while parent[i]!=i:
            parent[i]=parent[parent[i]];i=parent[i]
        return i
    es=[]
    for i in range(n):
        for j in range(i+1,n):
            length=math.sqrt(sum((a-b)**2 for a,b in zip(points[i],points[j])))
            es.append((length,i,j))
    es.sort()
    acc=0.;count=0
    for d,i,j in es:
        a,b=find(i),find(j)
        if a!=b:
            parent[a]=b;acc+=d;count+=1
            if count==n-1:break
    assert count==n-1
    return acc
def independently_estimate_twonn(points):
    points=sorted(set(points))
    n=len(points)
    assert n>=16
    ratios=[]
    for i in range(n):
        a=points[i]
        distances=sorted(sum((x-y)*(x-y) for x,y in zip(a,points[j]))
                         for j in range(n) if i!=j)
        first,second=distances[:2]
        if first>0 and second>first:
            ratios.append(0.5*math.log(second/first))
    assert len(ratios)>=n*3//4
    return 1/(sum(ratios)/len(ratios))
def main():
    assert len(sys.argv)==5,"verify.py MANIFEST NATIVE_GZIP METRICS_JSONL SCRATCH_CORPUS_FOLDER"
    man=json.loads(pathlib.Path(sys.argv[1]).read_text())
    assert man["schema"]=="ar018b/gutenberg-public-domain-v1"
    assert [r['gutenberg_id'] for r in man['documents']]==BOOKS
    sequence={}
    for doc in man["documents"]:
        ident=doc["gutenberg_id"]
        data=pathlib.Path(sys.argv[4],f"{ident}.txt").read_bytes()
        assert sha(data)==doc["source_sha256"],f"Gutenberg source sha mismatch {ident}"
        assert doc["source_url"]==f"https://www.gutenberg.org/cache/epub/{ident}/pg{ident}.txt"
        text=data.decode("utf-8",errors="replace")
        start=text.find("*** START OF")
        assert start>=0
        body_start=text.index("\n",start)+1
        body=text[body_start:]
        bbody=body.encode("utf8")
        offset=len(bbody)//5
        while (bbody[offset]&0xC0)==0x80:offset+=1
        end=min(len(bbody),offset+12000)
        while (bbody[end]&0xC0)==0x80:end-=1
        window=bbody[offset:end]
        assert sha(window)==doc["sample_window_sha256"],f"selected excerpt drift {ident}"
        assert body_start+offset==doc["selection_offset_bytes"] or (
            # Rust body_start is UTF-8 byte offset; body_start Python characters
            len(text[:body_start].encode("utf8"))+offset==doc["selection_offset_bytes"])
        v={x["condition"]:x["tokens"] for x in doc["variants"]}
        assert list(v)==["ordered","token_shuffled","block16_shuffled"]
        src=v["ordered"]
        assert len(src)==256
        assert v["token_shuffled"]==permute(src,18018+ident)
        blocks=[src[i:i+16] for i in range(0,256,16)]
        assert v["block16_shuffled"]==sum(permute(blocks,18019+ident),[])
        for x in doc["variants"]:
            assert token_sha(x["tokens"])==x["sequence_sha256"]
            assert sorted(x["tokens"])==sorted(src)
            sequence[ident,x["condition"]]=x["tokens"]
    counts=collections.Counter()
    previous={}
    embedding_lookup={}
    audit=[]
    stream_data=collections.defaultdict(list)
    source_seal=None;summary=None
    with gzip.open(sys.argv[2],"rt") as stream:
        for line in stream:
            x=json.loads(line)
            stage=x["stage"]
            if stage=="seal":
                assert source_seal is None;source_seal=x
                assert x["manifest_sha256"]==sha(pathlib.Path(sys.argv[1]).read_bytes())
                assert x["model_sha256"]==man["frozen_model_sha256"]
                assert x["tokenizer_sha256"]==man["original_tokenizer_sha256"]
                assert x["ambient_hidden_dim"]==1024
                assert x["no_training"] and x["S21_test_sealed"]
            elif stage=="summary":
                assert summary is None;summary=x
                assert x["native_original_steps"]==6144 and x["streams"]==24
                assert x["frozen_checkpoint_unchanged"]
            else:
                assert stage=="state"
                book=x["book"];condition=x["condition"];pos=x["position"]
                assert book in BOOKS
                assert (book,condition) in sequence
                assert x["token_id"]==sequence[book,condition][pos]
                assert pos==counts[book,condition]
                counts[book,condition]+=1
                for k in FIELDS:
                    assert all(isinstance(i,int) for i in x[k])
                    expected=64 if k in ("reader_q64","writer_candidate_k64","lexical_coarse64") else 1024
                    assert len(x[k])==expected,(k,len(x[k]))
                assert x["native_memory_visible"]==pos
                prior=previous.get((book,condition))
                assert x["committed_prev_k64"]==prior
                assert x["writer_one_step_lag_verified"]
                previous[book,condition]=x["writer_candidate_k64"]
                emb=tuple(x["input_embedding"])
                old=embedding_lookup.setdefault(x["token_id"],emb)
                assert old==emb,"same original BPE ID changes embedding across histories"
                stream_data[book,condition].append((x["token_id"],tuple(x["input_embedding"]),tuple(x["writer_candidate_k64"])))
            audit.append(stage)
    assert source_seal is not None and summary is not None
    assert len(counts)==24 and all(v==256 for v in counts.values())
    assert sum(counts.values())==6144
    met=[json.loads(s) for s in pathlib.Path(sys.argv[3]).read_text().splitlines()]
    seal=[r for r in met if r["stage"]=="seal"]
    final=[r for r in met if r["stage"]=="summary"]
    metrics=[r for r in met if r["stage"]=="metric"]
    assert len(seal)==len(final)==1
    assert len(metrics)==8*3*8+4,(len(metrics))
    assert final[0]["native_states"]==6144 and final[0]["streams"]==24
    # The ordered and shuffled variants have exactly the same static embedding multiset.
    for book in BOOKS:
        a={s[1] for s in stream_data[book,"ordered"]}
        for cond in ["token_shuffled","block16_shuffled"]:
            assert a=={s[1] for s in stream_data[book,cond]}
        e=[x for x in metrics if x["book"]==book and x["representation"]=="input_embedding"]
        assert len(e)==3
        base=e[0]
        for x in e[1:]:
            assert x["unique_count"]==base["unique_count"]
            assert x["runs"]==base["runs"],"same input BPE multiset must have same MST energies"
    # Independently implement exact graph Kruskal rather than the Rust Prim MST.
    key=next(x for x in metrics if x["book"]==11 and
        x["condition"]=="ordered" and x["representation"]=="writer_candidate_k64")
    samples=sorted({s[2] for s in stream_data[11,"ordered"]})
    seed=key["runs"][0]["seed"]
    inds=permute(range(len(samples)),seed)
    test_points=[samples[j] for j in inds[:16]]
    kruskal=kruskal_energy(test_points)
    prim=key["runs"][0]["mst_energy"][0]
    assert abs(kruskal-prim)<=max(1e-7,abs(prim)*1e-12),(prim,kruskal)
    for condition in ("ordered","token_shuffled"):
        observed=sorted({s[2] for s in stream_data[11,condition]})
        independently=independently_estimate_twonn(observed)
        result=next(x for x in metrics if x["book"]==11 and
            x["condition"]==condition and x["representation"]=="writer_candidate_k64")
        assert math.isclose(independently,result["twonn_dimension"],rel_tol=1e-12),(
            condition,independently,result["twonn_dimension"])
    controls={x["representation"]:x for x in metrics if x["condition"]=="synthetic_control"}
    assert set(controls)=={"sierpinski","uniform_square","uniform_cube","uniform_64d"}
    order=[controls[name]["median_mst_slope"] for name in ["sierpinski","uniform_square","uniform_cube","uniform_64d"]]
    assert all(a<b for a,b in zip(order,order[1:])),order
    print(json.dumps(dict(stage="independent_audit",verdict="PASS",
       corpus_sources_sha_verified=8,corpus_selection_windows_verified=8,
       original_token_multisets_identical_across_conditions=8,
       original_token_ids_verified=6144,original_native_rows=6144,
       exact_original_writer_one_step_lag_checks=6144,
       original_emb_identity_checks=6144,
       representation_vector_length_checks=6144*7,
       offline_metric_records=len(metrics),
       embedding_mst_exact_multiset_invariance_documents=8,
       independent_kruskal_n16_mst_match=True,
       independent_twonn_writer_order_and_shuffle_checks=2,
       control_slope_order_verified=True,
       source_documents=[r["gutenberg_id"] for r in man["documents"]],
       no_model_weights_loaded=True,S21_sealed=True),sort_keys=True))
if __name__=="__main__":main()
