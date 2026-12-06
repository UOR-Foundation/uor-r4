#!/usr/bin/env python3
"""AR027n saved-only original-native causal writer-key credit audit.
Independently recomputes exact integer original gradient products and their
signed round-shifts; checks physical causal writer address for every event.
Does not replay native BPTT or create an oracle/source-based training loss.
"""
import json,sys,collections,hashlib
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
def require(test,message):
 if not test:raise AssertionError(message)
def round18(x):return (x+(1<<17))>>18
def audit(path,topo):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 stage=collections.Counter(x["stage"] for x in rows)
 require(stage=={"seal":1,"identity_parity":1,"angular_finite_difference_probe":1,
   "AR027F_ORIGINAL_NATIVE_CREDIT_TRACE":96,"AR027F_TRACE_COMPLETE":1},"original native record census")
 seal=rows[0]
 require(seal["cross_plane_variant"]==topo and seal["original_checkpoint_sha256"]==MODEL
   and seal["original_tokenizer_sha256"]==TOK,"original frozen input identity")
 require(seal["train_articles"]==[0,2,3] and seal["strict_articles"]==[1,4,5],
         "original partition")
 require(seal["no_S21_TEST_access"] and seal["no_artifact_promotion"],
         "original native no-promotion")
 require(rows[-1]["frozen_model_unchanged"] and rows[-1]["no_model_promotion"]
   and rows[-1]["no_S21_TEST_access"],"original final seal")
 cases=[x for x in rows if x["stage"]=="AR027F_ORIGINAL_NATIVE_CREDIT_TRACE"
   and x["arm"]=="conditioned_upstream_original_BPE_train"]
 require(len(cases)==24 and len({(x["article"],x["reverse"],x["swap"],x["side"]) for x in cases})==24,"original TRAIN cases")
 events=[]
 distribution=collections.Counter()
 for x in cases:
  require(x["source_addresses_posthoc_grading_only"],"no oracle source loss")
  a0,a1=x["source_actor0_writer_step"],x["source_actor1_writer_step"]
  require(a0==x["source_actor0_value_step"]-1 and a1==x["source_actor1_value_step"]-1,
          "actual physical source writer one-step lag")
  for step in x["trace_rows"]:
   evs=step["n_nonzero_writer_score_credit"]
   require(len(evs)<=step["dz_nonzero"],"native dz event upper bound")
   for e in evs:
    require(e["read_step"]==step["step"] and e["centered_dz"]!=0,"real original positive score derivative")
    require(e["writer_key_step"]==e["source_value_step"]-1 and
      e["writer_key_step"]<e["read_step"],"writer-key physically causal one-step lag")
    q,k=e["query64"],e["key64"]
    require(len(q)==len(k)==64,"full native original Q/K vectors")
    dz=e["centered_dz"]
    rawq=[dz*int(v) for v in k]
    rawk=[dz*int(v) for v in q]
    shiftedq=[round18(y) for y in rawq]
    shiftedk=[round18(y) for y in rawk]
    pairs={
      "raw_dz_times_key_nonzero":sum(y!=0 for y in rawq),
      "raw_dz_times_query_nonzero":sum(y!=0 for y in rawk),
      "shifted_query_adjoint_nonzero":sum(y!=0 for y in shiftedq),
      "shifted_writer_adjoint_nonzero":sum(y!=0 for y in shiftedk),
      "raw_query_adjoint_L1":str(sum(abs(y) for y in rawq)),
      "raw_writer_adjoint_L1":str(sum(abs(y) for y in rawk)),
      "shifted_query_adjoint_L1":sum(abs(y) for y in shiftedq),
      "shifted_writer_adjoint_L1":sum(abs(y) for y in shiftedk)}
    for field,expected in pairs.items():
     require(e[field]==expected,f"exact original score-gradient product {field}")
    graded={ "article":x["article"],"reverse":x["reverse"],"swap":x["swap"],"side":x["side"],
      "query_read_step":e["read_step"],"writer_key_step":e["writer_key_step"],
      "source_value_step":e["source_value_step"],
      "dz":dz,"positive_weight_q15":e["positive_weight_q15"],
      "queried_actor_writer_step":[a0,a1][x["side"]],
      "other_actor_writer_step":[a1,a0][x["side"]],
      "correct_queried_actor_writer":e["writer_key_step"]==[a0,a1][x["side"]],
      "other_actor_writer":e["writer_key_step"]==[a1,a0][x["side"]],
      "protocol_writer":e["writer_key_step"]==3,
      "writer_shifted_L1":pairs["shifted_writer_adjoint_L1"],
      "query_shifted_L1":pairs["shifted_query_adjoint_L1"]}
    events.append(graded)
    distribution[e["writer_key_step"]]+=1
 require(sum(len(t["n_nonzero_writer_score_credit"]) for x in cases for t in x["trace_rows"])==len(events),"original native event census")
 return {"topology":topo,"sha256":hashlib.sha256(raw).hexdigest(),"records":len(rows),
  "TRAIN_cases":len(cases),"score_credit_events":len(events),
  "writer_step_counts":dict(sorted(distribution.items())),
  "queried_actor_writer_events":sum(x["correct_queried_actor_writer"] for x in events),
  "other_actor_writer_events":sum(x["other_actor_writer"] for x in events),
  "protocol_prefix_writer_events":sum(x["protocol_writer"] for x in events),
  "native_exact_shifted_writer_gradient_L1":sum(x["writer_shifted_L1"] for x in events),
  "native_exact_shifted_query_gradient_L1":sum(x["query_shifted_L1"] for x in events),
  "events":events}
if __name__=="__main__":
 require(len(sys.argv)==3,"usage audit.py original-ring1.jsonl original-ring7.jsonl")
 runs=[audit(a,b) for a,b in zip(sys.argv[1:],("ring1","ring7"))]
 require(runs[0]["score_credit_events"]==10 and runs[1]["score_credit_events"]==0,
         "original AR027f/n zero credit topology fact")
 print(json.dumps({"schema":"ar027n/original-native-writer-credit/1",
   "status":"PASS","scope":"saved-only independently recomputed exact integer dz Q/K derivative and causal writer route; no native BPTT replay",
   "runs":runs},indent=2,sort_keys=True))
