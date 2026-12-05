#!/usr/bin/env python3
"""Independent saved-only physical source margin audit, not native-engine reimplementation."""
import json,sys,hashlib,collections,statistics
EXPECTED_SHA="5ce123f876d36a7df2927cd5d582a58295a1b7947d0b3e0345a980631026f151"
M_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T_SHA="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
raw=open(sys.argv[1],"rb").read();assert hashlib.sha256(raw).hexdigest()==EXPECTED_SHA
rows=[json.loads(s) for s in raw.splitlines()];assert len(rows)==174
assert rows[0]["stage"]=="seal" and rows[0]["model_sha256"]==M_SHA and rows[0]["tokenizer_sha256"]==T_SHA and rows[0]["no_training"] is True and rows[0]["S21_TEST_unopened"] is True
assert rows[-1]["stage"]=="summary" and rows[-1]["relational_sessions"]==168 and rows[-1]["ordinary_controls"]==4 and rows[-1]["actual_native_relational_steps"]==6764
rr=[x for x in rows if x["stage"]=="relational"];ordr=[x for x in rows if x["stage"]=="ordinary"];assert len(rr)==168 and len(ordr)==4
for r in rr:
 assert r["reference_prepared_exact"] is True and r["physical_lag_exact"] is True
 assert r["loss"]==r["coarse_loss"]+r["fine_loss"]
 assert len(r["query_q64"])==len(r["writer_k64"])==64
 assert r["correct"]==(r["greedy"]==r["target"])
 assert r["fixed_actor0_score"]-r["fixed_actor1_score"]==(r["gold_score"]-r["rival_score"])*(1 if r["side"]==0 else -1)
 assert r["fixed_actor0_step"]==(r["gold_source_step"] if r["side"]==0 else r["rival_source_step"])
 assert r["fixed_actor1_step"]==(r["gold_source_step"] if r["side"]==1 else r["rival_source_step"])
assert len({(r["article"],r["reverse"],r["swap"],r["side"],r["condition"]) for r in rr})==168
original={(r["article"],r["reverse"],r["swap"],r["side"]):r for r in rr if r["condition"]=="original"};assert len(original)==56
per_pair=[];counts=collections.Counter()
for a in range(7):
 for rev in (False,True):
  for swap in (False,True):
   x=original[a,rev,swap,0];y=original[a,rev,swap,1]
   assert x["fixed_actor0_step"]==y["fixed_actor0_step"] and x["fixed_actor1_step"]==y["fixed_actor1_step"]
   assert x["fixed_actor0_step"]!=x["fixed_actor1_step"] and x["target"]!=y["target"]
   m0=x["fixed_actor0_score"]-x["fixed_actor1_score"];m1=y["fixed_actor0_score"]-y["fixed_actor1_score"]
   delta=m0-m1;counts["pair_count"]+=1;counts["physical_margin_moved"]+=m0!=m1;counts["correct_delta_direction"]+=delta>0;counts["first_actor_preferred_on_first_query"]+=m0>0;counts["second_actor_preferred_on_second_query"]+=m1<0;counts["reciprocal_source_preference"]+=m0>0 and m1<0;counts["reciprocal_greedy_correct"]+=x["correct"] and y["correct"]
   per_pair.append({"article":a,"reverse":rev,"swap":swap,"actor0_query_physical_margin":m0,"actor1_query_physical_margin":m1,"query_margin_delta":delta,"both_correct_preference":m0>0 and m1<0,"both_correct_greedy":x["correct"] and y["correct"]})
assert counts["pair_count"]==counts["physical_margin_moved"]==28
assert counts["correct_delta_direction"]==20 and counts["reciprocal_source_preference"]==0 and counts["reciprocal_greedy_correct"]==0
assert all(r["parity"] is True and r["loss"]==r["coarse_loss"]+r["fine_loss"] for r in ordr)
result={"schema":"ar019e/saved-only-physical-source-audit/1","native_receipt_sha256":EXPECTED_SHA,"model_sha256":M_SHA,"tokenizer_sha256":T_SHA,"exact_pair_coverage":True,"recorded_native_steps":6764,"original_actor_pairs":28,"source_score_consistency_checked":True,"independent_engine_reimplementation":False,"frozen_checkpoint_verification_from_receipt":True,"physical_margin_results":dict(counts),"delta_mean":statistics.mean(x["query_margin_delta"] for x in per_pair),"delta_median":statistics.median(x["query_margin_delta"] for x in per_pair),"per_pair":per_pair,"qualified_relational_computation":False}
with open(sys.argv[2],"w") as f:json.dump(result,f,indent=2,sort_keys=True);f.write("\n")
print(json.dumps({k:v for k,v in result.items() if k!="per_pair"},indent=2,sort_keys=True))
