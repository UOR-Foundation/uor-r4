#!/usr/bin/env python3
"""Independent saved-only AR-019g integer KV score and scalar-selection verifier.
Rebuilds all original kv_score arithmetic from recorded native Q/key state; no native inference.
"""
import json,sys,hashlib,collections,math
NATIVE_SHA="1da8625da5aa94430c9a0d9699993c7837406d84d6d43f3bfacb74961ba7df68"
MODEL_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKEN_SHA="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
KS=[8,16,32];AS=[-2,-1,0,1,2]
PANEL={"train24":24,"strict24":24,"rephrase24":24,"extra8":8,"ordinary16":16}
def sha(b):return hashlib.sha256(b).hexdigest()
raw=open(sys.argv[1],"rb").read();assert sha(raw)==NATIVE_SHA
assert sha(open(sys.argv[2],"rb").read())==MODEL_SHA
assert sha(open(sys.argv[3],"rb").read())==TOKEN_SHA
rr=[json.loads(l) for l in raw.splitlines()];assert len(rr)==99
seal=rr[0];cal=rr[-2];fin=rr[-1]
assert seal["stage"]=="seal" and seal["schema"]=="ar019g/native-query-delta/1"
assert seal["model_sha256"]==MODEL_SHA and seal["tokenizer_sha256"]==TOKEN_SHA
assert seal["anchor_k"]==KS and seal["factor_a"]==AS and seal["s21_test_unopened"] is True
assert seal["train_articles"]==[0,2,3] and seal["heldout_articles"]==[1,4,5]
assert fin["stage"]=="summary" and fin["original_prefixes"]==96 and fin["trained_scalar_calibration_only"] is True
rows=rr[1:-2];assert len(rows)==96 and all(r["stage"]=="prefix" for r in rows)
count=collections.Counter(r["panel"] for r in rows);assert dict(count)==PANEL
source_original={}
for item in (json.loads(s) for s in open(sys.argv[4])):
 if item["stage"]=="relational" and item["condition"]=="original":
  source_original[(item["article"],item["reverse"],item["swap"],item["side"])]=item
assert len(source_original)==56
s56=[json.loads(x) for x in open(sys.argv[5])];lexnext=next(x for x in s56 if x["stage"]=="input_seal")["lexical_heldout_contexts"]
lex={(x["article"],x["reverse"],x["swap"],x["side"]):x for x in lexnext};assert len(lex)==32
out={};scores={};rrvalues={};hitcounts={};per_panel={}
for r in rows:
 panel=r["panel"]
 assert panel in PANEL and r["native_reference_prepared_exact"] is True and r["physical_writer_lag_exact"] is True
 assert r["native_original_correct"]==(r["original_native_greedy"]==r["target"])
 assert len(r["query_final_q64"])==64 and r["prefix_len"]>=2
 keys=r["visible_keys_q64"];tokens=r["visible_tokens"];entries=r["visible_entry_ids"];steps=r["visible_steps"]
 assert len(keys)==len(tokens)==len(entries)==len(steps)>0 and len(set(entries))==len(entries)
 assert all(len(key)==64 for key in keys) and steps==sorted(steps) and all(0<step<r["prefix_len"] for step in steps)
 if panel in ("train24","strict24","extra8"):
  o=source_original[(r["article"],r["reverse"],r["swap"],r["side"])];assert (r["prefix_sha256"],r["target"],r["original_native_greedy"])==(o["prefix_sha256"],o["target"],o["greedy"])
 if panel=="rephrase24":
  o=lex[(r["article"],r["reverse"],r["swap"],r["side"])];assert (r["prefix_sha256"],r["target"])==(o["prefix_sha256"],o["target"])
 if panel=="train24":assert r["article"] in (0,2,3)
 if panel in ("strict24","rephrase24"):assert r["article"] in (1,4,5)
 if panel=="extra8":assert r["article"]==6
 assert len(r["variants"])==15
 vmap={(v["k"],v["a"]):v for v in r["variants"]};assert len(vmap)==15 and set(vmap)=={(k,a) for k in KS for a in AS}
 for k in KS:
  anchor=vmap[k,0]["anchor_q64"];assert len(anchor)==64
  for a in AS:
   v=vmap[k,a];assert v["anchor_q64"]==anchor
   effective=[min(max(q+a*(q-b),-(2**31)),2**31-1) for q,b in zip(r["query_final_q64"],anchor)]
   assert effective==v["effective_q64"]
   if a==0:assert effective==r["query_final_q64"]
   sc=[min(max((sum(q*b for q,b in zip(effective,key))+(1<<17))//(1<<18),-(2**31)),2**31-1) for key in keys]
   order=sorted(range(len(keys)),key=lambda j:(-sc[j],j));best=order[0]
   rank=next((i+1 for i,j in enumerate(order) if tokens[j]==r["target"]),None)
   assert (v["elected_entry"],v["elected_token"],v["elected_score"],v["target_rank"],v["copy_correct"])==(entries[best],tokens[best],sc[best],rank,tokens[best]==r["target"])
   if panel=="train24":
    rrvalues[k,a]=rrvalues.get((k,a),0)+(1/rank if rank else 0)
    hitcounts[k,a]=hitcounts.get((k,a),0)+int(tokens[best]==r["target"])
   per_panel.setdefault((panel,k,a),[]).append({"correct":int(tokens[best]==r["target"]),"rr":1/rank if rank else 0,"first":r["side"]==int(r["reverse"]),"key":(r["article"],r["reverse"],r["swap"]),"side":r["side"]})
assert len(rrvalues)==15 and cal["stage"]=="calibration" and cal["train_labels_only"] is True
assert len(cal["table"])==15
for tab in cal["table"]:
 pair=(tab["k"],tab["a"]);assert tab["train_copy_correct"]==hitcounts[pair] and math.isclose(tab["train_rr_sum"],rrvalues[pair],rel_tol=1e-13)
best=max(rrvalues,key=lambda x:(rrvalues[x],hitcounts[x],-abs(x[1]),-x[0],-x[1]));assert (cal["chosen_k"],cal["chosen_a"])==best
assert math.isclose(cal["train_reciprocal_rank_sum"],rrvalues[best],rel_tol=1e-13) and cal["train_copy_top1_correct"]==hitcounts[best]
base=(best[0],0)
for panel in PANEL:
 x=per_panel[panel,*best];z=per_panel[panel,*base];assert len(x)==PANEL[panel]
 result={"native_greedy_correct":sum(r["native_original_correct"] for r in rows if r["panel"]==panel),"baseline_copy_correct":sum(v["correct"] for v in z),"chosen_copy_correct":sum(v["correct"] for v in x),"baseline_rr_sum":sum(v["rr"] for v in z),"chosen_rr_sum":sum(v["rr"] for v in x)}
 if panel in ("strict24","rephrase24"):
  first=sum(v["correct"] for v in x if v["first"]);second=sum(v["correct"] for v in x if not v["first"])
  episodes=collections.defaultdict(list)
  for v in x:episodes[v["key"]].append(v)
  assert len(episodes)==12 and all(len(v)==2 for v in episodes.values())
  result.update({"first_correct":first,"second_correct":second,"reciprocal_episodes":sum(all(t["correct"] for t in v) for v in episodes.values())})
 out[panel]=result
assert best==(8,2)
qualified=(out["strict24"]["second_correct"]>=1 and out["strict24"]["reciprocal_episodes"]>=3 and out["strict24"]["chosen_rr_sum"]>out["strict24"]["baseline_rr_sum"] and out["ordinary16"]["chosen_copy_correct"]>=out["ordinary16"]["baseline_copy_correct"])
report={"schema":"ar019g/saved-only-native-score-audit/1","native_receipt_sha256":NATIVE_SHA,"checkpoint_sha256":MODEL_SHA,"tokenizer_sha256":TOKEN_SHA,"original_context_cross_receipt_verified":56,"rephrased_context_cross_receipt_verified":24,"original_kv_score_independently_recomputed":True,"integer_query_effective_recomputed":True,"train_only_calibration_recomputed":True,"full_native_engine_independently_reimplemented":False,"native_reference_prepared_parity_assertion_verified_from_receipt":True,"prefixes":96,"candidate_runs":1440,"chosen_k":best[0],"chosen_a":best[1],"panel_results":out,"strictly_qualified":qualified}
with open(sys.argv[6],"w") as f:json.dump(report,f,indent=2,sort_keys=True);f.write("\n")
print(json.dumps(report,indent=2,sort_keys=True))
