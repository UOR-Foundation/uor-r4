#!/usr/bin/env python3
"""Independent S34 full-native original-memory and self-fed output verifier.
No native inference, training, threshold tuning, or hidden TEST access.
"""
from pathlib import Path
from collections import defaultdict
import hashlib,json,os
ROOT=Path(__file__).resolve().parent
REG_SHA="ceafd8ff6772b3db3c175539fd50d7fe05511b7156f3b5066c9fe0f3bebdc14e"
INPUT_SHA="5fd29020a0e0bb7b60b3d44424f7a30bd66fc4f33fdbc8dfe1d402e76a24e6b4"
MODEL_SHA="eda9d3614d053c0afadf421ccc12e23be77158e346b31da5df830bdce15890ed"
PRIOR_SHA="69f95682b0512ebf8b5d721c2885377ff11aec8e55b5abb5a635e9f58bed9171"
OLD_ARMS={"stock","learned","wrong","exchanged","oracle_capture","oracle_all","instant","unprotected","episode_protect"}
ALL=OLD_ARMS|{"joint_episode"}
def sha(b):return hashlib.sha256(b).hexdigest()
def read(path):return [json.loads(line) for line in path.read_bytes().splitlines() if line]
def k(r):return tuple(r[x] for x in ("pair","template","order","assignment","ask"))
def context(r):return k(r)[:-1]
def calc(r):
    assert len(r["values"])==2 and len(r["ends"])==3
    assert r["target"] in (0,1) and r["ask"] in (0,1)
    assert len(r["memory"])==len(r["write_codes"]) and len(r["events"])==len(r["ids"])
    assert len(r["generated"])>=1
    assert all(len(e)==7 and isinstance(e[3],int) for e in r["memory"])
    mem={e[0]:e for e in r["memory"]}
    assert len(mem)==len(r["memory"])
    a=mem[r["values"][r["target"]]]
    b=mem[r["values"][1-r["target"]]]
    assert a[1]==r["expected_id"]
    full=all(e[0]==a[0] or e[3]<a[3] for e in r["memory"])
    formatted_text=r["decoded_text"].strip()
    clean=formatted_text[:-1] if formatted_text.endswith(".") else formatted_text
    formatted=r["stop"]=="eos" and clean.rstrip()==r["expected_word"]
    exact=r["generated"]==[r["expected_id"],r["eos_id"]]
    assert r["strict"]==exact and r["formatted"]==formatted
    if a[6]>=0: assert a[6]<a[0]
    return {
        "source_pair":int(a[3]>b[3]),"full_first":int(full),
        "sparse_positive":int(a[4]>0),
        "first_token":int(r["generated"][0]==r["expected_id"]),
        "formatted":int(formatted),"natural_eos":int(r["stop"]=="eos"),
        "strict":int(exact),"target_origin":int(a[6]==r["ends"][r["target"]]),
        "writer_first":int(mem[r["values"][0]][6]==r["ends"][0]),
        "writer_second":int(mem[r["values"][1]][6]==r["ends"][1]),
        "query_origin":int(r["events"][-1][4]==r["ends"][2])
    }
def audit(split,pth,prior=None,presealed=None):
    rows=read(pth)
    count={"multi_dev":32,"multi_posthoc":32,"prospective":64}[split]
    assert len(rows)==count*10
    assert {r["arm"] for r in rows}==ALL
    assert all(r["split"]==split for r in rows)
    assert {k(r) for r in rows}==({(a,t,o,s,q) for a in range(30,31) for t in range(4) for o in (0,1) for s in (0,1) for q in (0,1)}
        if split=="multi_dev" else
        {(a,t,o,s,q) for a in range(31,32) for t in range(4) for o in (0,1) for s in (0,1) for q in (0,1)}
        if split=="multi_posthoc" else
        {(a,t,o,s,q) for a in range(32,36) for t in range(2) for o in (0,1) for s in (0,1) for q in (0,1)})
    assert len({(k(r),r["arm"]) for r in rows})==len(rows)
    if prior is not None:
        old=read(prior)
        assert sha(prior.read_bytes())==PRIOR_SHA
        existing={ (k(r),r["arm"]):r for r in old if r["pair"]==(30 if split=="multi_dev" else 31)}
        assert len(existing)==count*9
        for r in rows:
            if r["arm"] not in OLD_ARMS:continue
            a=r.copy()
            for f in ("joint_source_captures","joint_query_captures","joint_source_commits","joint_capture_vetoes"):
                assert a.pop(f)==0
            a["split"]="fresh"
            assert a==existing[k(r),r["arm"]],f"prior original-arm drift: {split}/{k(r)}/{r['arm']}"
    if presealed is not None:
        exact={k(r):r for r in read(presealed)}
        assert len(exact)==count
        for r in rows:
            orig=exact[k(r)]
            for f in ("ids","names","words","ends","values","target","expected_id"):
                assert r[f]==orig[f],f"presealed token mismatch {k(r)}/{f}"
    grouped=defaultdict(list)
    for r in rows:grouped[(r["arm"],context(r))].append((r,calc(r)))
    out={}
    for arm in sorted(ALL):
        pairs=[(key,p) for key,p in grouped.items() if key[0]==arm]
        assert len(pairs)==count//2 and all(len(p)==2 and {r["ask"] for r,_ in p}=={0,1} for _,p in pairs)
        flat=[(r,z) for _,pair in pairs for r,z in pair]
        s={field:sum(z[field] for _,z in flat) for field in flat[0][1]}
        s["questions"]=count;s["contexts"]=count//2
        s["reciprocal_full"]=sum(all(z["full_first"] for _,z in p) for _,p in pairs)
        s["complete_actor_pairs"]=sum(all(all(z["full_first"] for _,z in p) for (name,c),p in pairs if c[0]==actor)
            for actor in sorted({r["pair"] for r,z in flat}))
        s["by_wording"]={str(t):{
          "questions":sum(r["template"]==t for r,z in flat),
          "formatted":sum(z["formatted"] for r,z in flat if r["template"]==t),
          "reciprocal_full":sum(all(z["full_first"] for _,z in p) for (name,c),p in pairs if c[1]==t)
          } for t in sorted({r["template"] for r,z in flat})}
        for f in ("joint_source_captures","joint_query_captures","joint_source_commits","joint_capture_vetoes"):
            s[f]=sum(r[f] for r,z in flat)
        assert not any(s[f] for f in ("joint_source_captures","joint_query_captures","joint_source_commits","joint_capture_vetoes")) or arm=="joint_episode"
        out[arm]=s
    return {"split":split,"native_sha256":sha(pth.read_bytes()),"original_arm_exact_parity":prior is not None,
        "presealed_token_parity":presealed is not None,"controls":out}
def main():
    assert sha((ROOT/"evidence/ROSTER.json").read_bytes())==REG_SHA
    assert sha((ROOT/"evidence/PROSPECTIVE-INPUTS.jsonl").read_bytes())==INPUT_SHA
    assert sha((ROOT/"evidence/JOINT-TRAINED.json").read_bytes())==MODEL_SHA
    m=json.loads((ROOT/"evidence/JOINT-TRAINED.json").read_bytes())
    assert set(m)=={"capture_source","capture_query","commit_source"}
    assert all(len(g["rules"])==15 and 0<=g["threshold"]<=16 for g in m.values())
    prior=Path(os.environ.get("S34_PRIOR_FRESH_NATIVE",
      str(Path.home()/"uor-r4-ncq-001s32-main/docs/loop/tasks/end-to-end-integration/ncq-001s/s32b/evidence/FRESH-NATIVE-ONCE.jsonl")))
    dev=audit("multi_dev",ROOT/"evidence/DEV-NATIVE-ONCE.jsonl",prior)
    historical=audit("multi_posthoc",ROOT/"evidence/POSTHOC-NATIVE-ONCE.jsonl",prior)
    prospective=audit("prospective",ROOT/"evidence/PROSPECTIVE-NATIVE-ONCE.jsonl",
        presealed=ROOT/"evidence/PROSPECTIVE-INPUTS.jsonl")
    print(json.dumps({"schema":"ncq001s34/full-native-verification/1",
      "roster_sha":REG_SHA,"tokenized_input_sha":INPUT_SHA,"frozen_trained_model_sha":MODEL_SHA,
      "old_S21_TEST_unopened":True,
      "multi_training_rows":576,"no_dev_or_transfer_retuning":True,
      "prior_S32B_controls_compared_exactly":True,
      "dev":dev,"historical_transfer":historical,"prospective":prospective},indent=2,sort_keys=True))
if __name__=="__main__":main()
