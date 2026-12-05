#!/usr/bin/env python3
"""Saved-only independently built lexical/causal receipt audit for AR-019d.
Validates native receipts and original source and token identities; does not reimplement native engine.
"""
import sys, json, hashlib, collections, re, struct
M_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T_SHA="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
EXPECTED_SHA="f9214275feafdb934ef87511ef9dd077b6299a25519f44bfc1e28d57370fab4b"
ACTORS=["Adela","Annika","Aurelia","Cordelia","Callahan","Fintan","Avalon","Halcyon","Bastian","Cillian","Celina","Evelina","Delphine","Emmeline"]
VALUES=["arrow","balloon","barrel","baseball","beach","bicycle","bookshelf","branch","bridge","bucket","cabinet","castle","chair","cloth"]
IRRELEVANT="The clock ticked quietly on the distant wall."
ORDINARY=["The river flowed beneath the ancient bridge","Soft rain settled across the distant valley","Quiet footsteps echoed along the empty corridor","Bright stars appeared above the mountain ridge"]
def fact(i,side,swap):return f"{ACTORS[2*i+side]} carried the {VALUES[2*i+(side^int(swap))]}."
def passage(i,rev,swap):return " ".join([fact(i,j,swap) for j in ([1,0] if rev else [0,1])])
def text(i,rev,swap,side,cond):
 p=passage(i,rev,swap);q=f"What did {ACTORS[2*i+side]} carry?"
 return {"original":f"{p} {q}","irrelevant_before":f"{IRRELEVANT} {p} {q}","irrelevant_after":f"{p} {IRRELEVANT} {q}"}[cond]
def sha(b):return hashlib.sha256(b).hexdigest()
raw=open(sys.argv[1],"rb").read();assert sha(raw)==EXPECTED_SHA
rows=[json.loads(s) for s in raw.splitlines()];assert len(rows)==174
seal=rows[0];final=rows[-1];assert seal["stage"]=="seal" and seal["model_sha256"]==M_SHA and seal["tokenizer_sha256"]==T_SHA and seal["no_training"]==True and seal["S21_TEST_unopened"]==True
assert seal["irrelevant_sentence"]==IRRELEVANT and seal["ordinary_controls"]==ORDINARY and seal["total_relational_sessions"]==168
assert final["stage"]=="summary" and final["relational_sessions"]==168 and final["actual_native_relational_steps"]==6764 and final["ordinary_controls"]==4 and final["frozen_model_unchanged"]==True
rr=rows[1:-5];ordinary=rows[-5:-1];assert len(rr)==168 and len(ordinary)==4
lookup={};count=collections.Counter();positive=collections.Counter();rank=collections.Counter();correct=collections.Counter();loss=collections.Counter();agreements=collections.Counter();changed=collections.Counter();episode=collections.defaultdict(dict)
for r in rr:
 assert r["stage"]=="relational" and r["reference_prepared_exact"]==True and r["physical_lag_exact"]==True and r["s21_sealed"]==True
 i=r["article"];side=r["side"];rev=r["reverse"];swap=r["swap"];cond=r["condition"]
 assert type(i)==int and 0<=i<7 and type(side)==int and side in (0,1) and type(rev)==bool and type(swap)==bool
 assert cond in ("original","irrelevant_before","irrelevant_after")
 key=(i,rev,swap,side,cond);assert key not in lookup;lookup[key]=r
 assert r["source_text"]==text(i,rev,swap,side,cond)
 assert r["target"]==r["gold_id"] and r["gold_id"]!=r["rival_id"] and r["correct"]==(r["greedy"]==r["target"])
 assert r["gold_source_step"]!=r["rival_source_step"] and r["gold_source_step"]<r["prefix_len"] and r["rival_source_step"]<r["prefix_len"]
 assert len(r["query_q64"])==len(r["writer_k64"])==64
 assert r["loss"]==r["coarse_loss"]+r["fine_loss"] and r["loss"]>=0
 count[cond]+=1;positive[cond]+=int(r["gold_positive"]);rank[cond]+=int(r["gold_rank"]==1);correct[cond]+=int(r["correct"]);loss[cond]+=r["loss"]
 episode[(i,rev,swap,cond)][side]=r
for i in range(7):
 for rev in (False,True):
  for swap in (False,True):
   for side in (0,1):
    group=[lookup[i,rev,swap,side,c] for c in ("original","irrelevant_before","irrelevant_after")]
    assert len({x["target"] for x in group})==1 and len({x["rival_id"] for x in group})==1
    assert all(x["gold_rank"]>=1 for x in group)
    assert all(x["prefix_sha256"]!=group[0]["prefix_sha256"] for x in group[1:])
    for alt in group[1:]:changed[alt["condition"]]+=int(alt["greedy"]!=group[0]["greedy"]);agreements[alt["condition"]]+=int(alt["correct"]==group[0]["correct"])
for i in range(7):
 for rev in (False,True):
  for swap in (False,True):
   for cond in ("original","irrelevant_before","irrelevant_after"):
    two=episode[i,rev,swap,cond]
    assert sorted(two)==[0,1]
for j,x in enumerate(ordinary):
 assert x["stage"]=="ordinary" and x["id"]==j and x["text"]==ORDINARY[j] and x["correct"]==(x["greedy"]==x["target"]) and x["loss"]==x["coarse_loss"]+x["fine_loss"] and x["parity"]==True
out={"schema":"ar019d/independent-saved-receipt-audit/1","native_receipt_sha256":EXPECTED_SHA,"native_engine_independently_reimplemented":False,"model_sha256":M_SHA,"tokenizer_sha256":T_SHA,"rows":len(rows),"relational_sessions":len(rr),"ordinary_controls":len(ordinary),"recorded_native_steps":6764,"source_text_reconstructed":True,"group_targets_invariant":True,"source_occurrence_indexes_verified_from_native_receipts_not_independent_tokenizer":True,"frozen_input_sha256_claim_verified_against_receipts":True,"actual_source_checksum_files_not_reopened":True,"counts":dict(count),"correct":dict(correct),"rank1":dict(rank),"positive":dict(positive),"loss_sum":dict(loss),"greedy_changed_vs_original":dict(changed),"ordinary_correct":sum(x["correct"] for x in ordinary),"reciprocal_full_correct_by_condition":{cond:sum(all(two[j]["correct"] and two[j]["gold_rank"]==1 for j in (0,1)) for (i,rev,swap,c),two in episode.items() if c==cond) for cond in ("original","irrelevant_before","irrelevant_after")},"qualified":False}
with open(sys.argv[2],"w") as f:json.dump(out,f,indent=2,sort_keys=True);f.write("\n")
print(json.dumps(out,indent=2,sort_keys=True))
