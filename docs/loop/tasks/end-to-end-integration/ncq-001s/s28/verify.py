#!/usr/bin/env python3
"""Independent integer simulation of native lifting-butterfly forward and all S28 locked grades.
Uses published frozen state archive and locked shears, never the Rust model.
"""
from pathlib import Path
import json,hashlib,sys
BASE=Path(__file__).resolve().parent
D=64
ARCHIVE_SHA="e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6"
def sha(b):return hashlib.sha256(b).hexdigest()
def roundq(x):return max(-(1<<22),min(1<<22,(x+16384)>>15))
def beta(a):
    a2=(a*a+16384)>>15
    denom=32768+a2
    num=-2*a*32768
    val=((num+denom//2)//denom) if num>=0 else -((-num+denom//2)//denom)
    return max(-32767,min(32767,val))
def forward(vec,shears):
    v=vec.copy()
    assert len(v)==D and len(shears)==6*D//2
    for stage in range(6):
        stride=1<<stage;pair=0
        for base in range(0,D,2*stride):
            for off in range(stride):
                i=base+off;j=i+stride
                alpha=shears[stage*D//2+pair]
                b=beta(alpha)
                a1=v[i]+roundq(alpha*v[j])
                b1=v[j]+roundq(b*a1)
                a2=a1+roundq(alpha*b1)
                assert -(1<<31)<=a2<(1<<31) and -(1<<31)<=b1<(1<<31)
                v[i],v[j]=a2,b1
                pair+=1
        assert pair==D//2
    return v
def kv(q,k):
    assert len(q)==len(k)==D
    return max(-(1<<31),min((1<<31)-1,(sum(x*y for x,y in zip(q,k))+(1<<17))>>18))
def margin(row,mode,shears):
    query=row["question_after_actor"]["n"] if mode in ("read_latch","both_latches") else row["question_assistant_end"]["n"]
    writer="source_actor_end" if mode in ("write_latch","both_latches") else "writer"
    v=forward(query,shears)
    s=row["side"]
    gold=row["writers"][s][writer]["n"]
    other=row["writers"][1-s][writer]["n"]
    return kv(v,gold)-kv(v,other)
def grade(rows,mode,shears):
    arr=sorted(rows,key=lambda r:(r["article"],r["reversed"],r["swapped_assignment"],r["side"]))
    assert len(arr)%8==0
    individual=reciprocal=complete=0
    minimum=2**63-1;total=0
    for article in range(0,len(arr),8):
        full=True
        for i in range(article,article+8,2):
            assert (arr[i]["side"],arr[i+1]["side"])==(0,1)
            a=margin(arr[i],mode,shears);b=margin(arr[i+1],mode,shears)
            individual+=(a>0)+(b>0)
            minimum=min(minimum,a,b);total+=a+b
            ok=a>0 and b>0
            reciprocal+=int(ok);full=full and ok
        complete+=int(full)
    return {"articles":len(arr)//8,"conditions":len(arr)//2,"questions":len(arr),
       "articles_complete":complete,"reciprocal":reciprocal,
       "individual":individual,"minimum":minimum,"mean":total/len(arr)}
def shear_hash(v):return sha(b"".join(int(x).to_bytes(2,"little",signed=True) for x in v))
def main():
    assert len(sys.argv)==2
    scratch=Path(sys.argv[1])
    b=(BASE.parent/"s26/evidence/native56.jsonl").read_bytes()
    assert sha(b)==ARCHIVE_SHA
    rows=[json.loads(x) for x in b.splitlines()]
    assert len(rows)==56
    combos={(a,o,s,t) for a in range(7) for o in (False,True) for s in (False,True) for t in (0,1)}
    assert {(r["article"],r["reversed"],r["swapped_assignment"],r["side"]) for r in rows}==combos
    frozen=tuple([0]*(6*D//2))
    for mode in ("actual","read_latch","write_latch","both_latches"):
        # Distinguish exact native identity: no learned movement whatsoever.
        for r in rows[:3]:
            inp=r["question_after_actor"]["n"] if mode in ("read_latch","both_latches") else r["question_assistant_end"]["n"]
            assert forward(inp,frozen)==inp
    l=(scratch/"S28-DEV-LOCK.json").read_bytes()
    t=(scratch/"S28-TRANSFER-ONCE.jsonl").read_bytes()
    lock=json.loads(l);test=json.loads(t)
    assert lock["schema"]=="ncq001s28/1" and lock["archive_sha"]==ARCHIVE_SHA
    assert lock["code_sha"]==sha((BASE/"src/main.rs").read_bytes())
    assert lock["order_sha"]==sha((BASE.parent/"S28-ORDER.md").read_bytes())
    assert lock["transfer_opened"]==False
    assert test["schema"]=="ncq001s28transfer/1" and test["lock_sha"]==sha(l)
    assert test["posthoc_already_exposed"]==True and test["original_S21_TEST_unopened"]==True
    assert len(lock["selected"])==len(test["results"])==12
    report=[]
    for entry in lock["selected"]:
        mode,arm=entry["mode"],entry["arm"]
        assert mode in ("actual","read_latch","write_latch","both_latches")
        assert arm in ("aligned","exchanged","frozen")
        shears=entry["shears"]
        assert len(shears)==192 and all(-8192<=x<=8192 for x in shears)
        assert entry["shears_sha"]==shear_hash(shears)
        assert arm!="frozen" or shears==[0]*192
        selected=next(x for x in test["results"] if x["mode"]==mode and x["arm"]==arm)
        for f in ("seed","step","epoch","shears_sha","train","dev"):
            assert selected[f]==entry[f],f"Locked {mode}/{arm} mismatch {f}"
        gtrain=grade([r for r in rows if r["article"]<4],mode,shears)
        gdev=grade([r for r in rows if r["article"]==4],mode,shears)
        gtest=grade([r for r in rows if r["article"]>=5],mode,shears)
        for observed,expected,name in ((entry["train"],gtrain,"train"),(entry["dev"],gdev,"dev"),(selected["posthoc_transfer"],gtest,"transfer")):
            assert observed==expected, f"Incorrect independent native integer forward {mode}/{arm}/{name}: {observed}, {expected}"
        report.append({"mode":mode,"arm":arm,"seed":entry["seed"],"step":entry["step"],
          "epoch":entry["epoch"],"shears_sha":entry["shears_sha"],
          "train":gtrain,"dev":gdev,"posthoc_transfer":gtest})
    out={"schema":"ncq001s28-native-forward-independent/1","archive_sha":sha(b),
      "lock_sha":sha(l),"transfer_sha":sha(t),"actor_pair_count":7,
      "native_integer_forward_reconstructed":True,"train_actor_pairs":4,
      "dev_actor_pairs":1,"posthoc_transfer_actor_pairs":2,
      "original_S21_TEST_unopened":True,"original_model_updated":False,
      "results":report}
    print(json.dumps(out,sort_keys=True,indent=2))
if __name__=="__main__":main()
