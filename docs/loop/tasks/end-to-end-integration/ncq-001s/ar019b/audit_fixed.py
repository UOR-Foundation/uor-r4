#!/usr/bin/env python3
"""Independent saved-only exact fixed-target audit, no frozen model loaded."""
import sys,json,collections,hashlib,struct,math,numpy as np
MANIFEST_SHA="5e1cd200e5e1a92d2ac091802cd9959b7dce4d6a9206ab24451e3166d1378b2a"
MODEL_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
POSITIONS=[511,639,767,895,1022]
CONDITIONS=["ordered","block32_reversed","paragraph_reversed","sentence_reversed","token_shuffled"]
def digest(b):return hashlib.sha256(b).hexdigest()
def encoded(x):return struct.pack("<%dH"%len(x),*x)
def reversed_groups(x,cuts):
 ends=[0]+sorted(set(c for c in cuts if c>0 and c<len(x)))+[len(x)]
 groups=[x[a:b] for a,b in zip(ends,ends[1:])];return sum(groups[:-1][::-1]+groups[-1:],[])
def variant(orig,paragraph,sentence,book,p,mode):
 split=len(orig)-64;far=orig[:split]
 if mode=="block32_reversed":
  n=split//32;chunks=[far[i:i+32] for i in range(0,n*32,32)];far=sum(chunks[::-1],[])+far[n*32:]
 elif mode=="paragraph_reversed":far=reversed_groups(far,[c for c in paragraph if c<split])
 elif mode=="sentence_reversed":far=reversed_groups(far,[c for c in sentence if c<split])
 elif mode=="token_shuffled":
  seed=19020019+book*100+p
  for i in range(len(far)-1,0,-1):
   seed^=(seed<<13)&((1<<64)-1);seed^=seed>>7;seed^=(seed<<17)&((1<<64)-1);seed&=(1<<64)-1
   j=seed%(i+1);far[i],far[j]=far[j],far[i]
 result=far+orig[split:];assert len(result)==len(orig) and result[split:]==orig[split:] and sorted(result)==sorted(orig)
 return result
mbytes=open(sys.argv[1],"rb").read();assert digest(mbytes)==MANIFEST_SHA;m=json.loads(mbytes)
fbytes=open(sys.argv[2],"rb").read();data=[json.loads(l) for l in fbytes.splitlines()];assert len(data)==77
seal=data[0];summary=data[-1];assert seal["stage"]=="seal" and seal["model_sha256"]==MODEL_SHA and seal["manifest_sha256"]==MANIFEST_SHA and seal["positions"]==POSITIONS
assert summary["stage"]=="summary" and summary["runs"]==75 and summary["steps"]==57585
by={(r["book"],r["position"],r["condition"]):r for r in data[1:-1]};assert len(by)==75
for d in m["documents"]:
 if not d["eligible"]:continue
 book=d["book"];orig=d["variants"][0]["tokens"];pa=[z[1] for z in d["paragraph_cuts"]];se=[z[1] for z in d["sentence_cuts"]]
 for p in POSITIONS:
  prefix=orig[:p+1];target=orig[p+1];expected_tail=digest(encoded(prefix[-64:]));expected_original=digest(encoded(prefix))
  for mode in CONDITIONS:
   r=by[(book,p,mode)];v=variant(prefix,pa,se,book,p,mode)
   assert r["original_prefix_len"]==p+1 and r["prefix_sha256"]==digest(encoded(v))
   assert r["original_prefix_sha256"]==expected_original and r["fixed_tail_sha256"]==expected_tail
   assert r["target"]==target and r["correct"]==(r["greedy"]==target)
   assert r["loss"]==r["coarse_loss"]+r["fine_loss"] and r["parity"] is True
   assert len(r["q64"])==len(r["k64"])==64
rows=[]
for mode in CONDITIONS[1:]:
 delta=[];greedy=0;correct=0; qdistance=[]
 for book in [11,98,345]:
  for p in POSITIONS:
   base=by[book,p,"ordered"];r=by[book,p,mode];delta.append(r["loss"]-base["loss"]);greedy+=r["greedy"]!=base["greedy"];correct+=int(r["correct"])
   qdistance.append(float(np.linalg.norm(np.asarray(r["q64"],dtype=np.float64)-np.asarray(base["q64"],dtype=np.float64))))
 rows.append({"condition":mode,"mean_loss_delta":sum(delta)/15,"positive_loss_delta":sum(v>0 for v in delta),"negative_loss_delta":sum(v<0 for v in delta),"greedy_changed":greedy,"correct":correct,"mean_reader_q64_delta_l2":sum(qdistance)/15})
report={"schema":"ar019c/fixed-target-independent-audit/1","original_native_sha256":digest(fbytes),"manifest_sha256":MANIFEST_SHA,"model_sha256":MODEL_SHA,"sessions":75,"steps":57585,"distinct_fixed_targets":15,"base_correct":sum(by[b,p,"ordered"]["correct"] for b in [11,98,345] for p in POSITIONS),"independent_manifest_reconstruction":True,"permutations_exact":True,"fixed_last_64_exact":True,"reference_prepared_parity_claim_checked_in_receipts":True,"native_parity_independently_reimplemented":False,"paired_results":rows,"learning_qualified":False}
with open(sys.argv[3],"w") as f:json.dump(report,f,indent=2,sort_keys=True);f.write("\n")
print(json.dumps(report,indent=2))
