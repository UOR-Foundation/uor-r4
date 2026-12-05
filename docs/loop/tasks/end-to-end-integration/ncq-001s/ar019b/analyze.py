#!/usr/bin/env python3
"""Saved-only independent AR-019b native receipt audit and bounded metrology.
Not serving code. No model checkpoint opened. Treat sequence prediction tasks as different.
"""
import sys,json,hashlib,collections,math,statistics,struct
import numpy as np
from scipy.spatial import cKDTree
from scipy.sparse.csgraph import minimum_spanning_tree
from scipy.spatial.distance import pdist,squareform
MANIFEST_SHA="5e1cd200e5e1a92d2ac091802cd9959b7dce4d6a9206ab24451e3166d1378b2a"
MODEL_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
PROBES=[63,127,191,255,319,383,447,511,575,639,703,767,831,895,959,1022]
SEEDS=[1818,1819,1820,1821]
SIZES=[16,32,64,128,256]
def sha(data):return hashlib.sha256(data).hexdigest()
def two_nn(a):
 d,_=cKDTree(a).query(a,k=3)
 z=np.log(d[:,2]/d[:,1]);z=z[np.isfinite(z)&(z>0)]
 return float(1/z.mean()) if len(z)>=len(a)*.75 and z.mean()>1e-9 else None
def mst_slope(a):
 vals=[]
 for seed in SEEDS:
  rng=np.random.default_rng(seed)
  order=rng.permutation(len(a))
  xx=[];yy=[]
  for n in SIZES:
   sub=a[order[:n]]
   mat=squareform(pdist(sub))
   w=minimum_spanning_tree(mat).sum()
   if w>0:xx.append(math.log(n));yy.append(math.log(float(w)))
  vals.append(float(np.polyfit(xx,yy,1)[0]) if len(xx)>=3 else None)
 return vals
manifest_bytes=open(sys.argv[1],"rb").read();assert sha(manifest_bytes)==MANIFEST_SHA
manifest=json.loads(manifest_bytes); docs={int(d["book"]):d for d in manifest["documents"] if d["eligible"]};assert set(docs)=={11,98,345}
expected={(b,v["condition"]):v for b,d in docs.items() for v in d["variants"]};assert len(expected)==15
states=collections.defaultdict(list); streams={};seal=None;summary=None
with open(sys.argv[2]) as f:
 for line in f:
  x=json.loads(line);stage=x["stage"]
  if stage=="seal":assert seal is None;seal=x;continue
  if stage=="summary":assert summary is None;summary=x;continue
  k=(x["book"],x["condition"]);assert k in expected
  if stage=="stream":assert k not in streams;streams[k]=x
  elif stage=="state":states[k].append(x)
  else:raise ValueError(stage)
assert seal["model_sha256"]==MODEL_SHA and seal["manifest_sha256"]==MANIFEST_SHA
assert seal["loss_sample_positions"]==PROBES
assert (summary["steps"],summary["streams"])==(15360,15)
assert len(states)==len(streams)==15
rows=[]
for k,v in expected.items():
 x=states[k];assert len(x)==1024 and streams[k]["rows"]==1024
 tok=v["tokens"];assert len(tok)==1024;assert sha(struct.pack("<1024H",*tok))==v["sha256"]
 assert all(r["pos"]==i and r["token"]==tok[i] and r["next"]==(tok[i+1] if i<1023 else None) for i,r in enumerate(x))
 assert all(bool(r["correct"])==(r["greedy"]==r["next"] if i<1023 else False) for i,r in enumerate(x))
 assert all(r["parity"] is True for r in x)
 assert all(len(r["q64"])==len(r["k64"])==64 for r in x)
 idx=[i for i,r in enumerate(x) if r["sampled_loss"] is not None];assert idx==PROBES
 assert all(r["sampled_loss"]==r["sampled_coarse_loss"]+r["sampled_fine_loss"] for r in x if r["sampled_loss"] is not None)
 corr=sum(bool(r["correct"]) for r in x);loss=sum(r["sampled_loss"] or 0 for r in x)
 assert corr==streams[k]["correct"] and loss==streams[k]["loss_sample_sum"]
 record={"book":k[0],"condition":k[1],"correct":corr,"accuracy":corr/1023,"sampled_loss_mean":loss/16,"sampled_loss_sum":loss}
 for field in ("q64","k64","coarse_hidden","fine_hidden"):
  a=np.asarray([r[field] for r in x],dtype=np.float64)
  d=cKDTree(a).query(a,k=2)[0][:,1]
  record[field+"_duplicates"]=int(np.sum(d==0))
  dim=two_nn(a);record[field+"_twonn"]=dim
  record[field+"_mst_slopes"]=mst_slope(a)
 rows.append(record)
summary_out={"schema":"ar019b/saved-only-metrology/1","receipt_sha256":sha(open(sys.argv[2],"rb").read()),"manifest_sha256":MANIFEST_SHA,"model_sha256":MODEL_SHA,"records":len(rows),"states":sum(map(len,states.values())),"sampled_losses":240,"field_exploratory_only":True,"independent_audit":"PASS","rows":rows}
with open(sys.argv[3],"w") as f:json.dump(summary_out,f,indent=2,sort_keys=True);f.write("\n")
for r in rows:print(r["book"],r["condition"],"correct",r["correct"],"lossmean",round(r["sampled_loss_mean"],1),"q64TwoNN",round(r["q64_twonn"],2) if r["q64_twonn"] is not None else None,"k64TwoNN",round(r["k64_twonn"],2) if r["k64_twonn"] is not None else None)
print("AR019B_SAVED_ONLY_AUDIT_PASS",len(rows),summary_out["states"],summary_out["sampled_losses"])
