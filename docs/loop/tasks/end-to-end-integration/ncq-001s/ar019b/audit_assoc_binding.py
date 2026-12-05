#!/usr/bin/env python3
"""Independent saved-only verifier for 1512 generic ngram binding configurations.
Reconstructs raw-token matching, next-token-only training selection and heldout gates;
no native engine or model weights are run by this auditor.
"""
import sys,json,hashlib,collections
EXPECTED_SHA="28c653f9b4bc4081cdb5834a7442551c28084fb57e8fd47ffd96a7e6eeeaa721"
MODEL_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK_SHA="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
def sha(b):return hashlib.sha256(b).hexdigest()
def pack(seq):return b"".join(int(x).to_bytes(2,"little") for x in seq)
def match(seq,cfg):
 q,le,d,last=cfg;n=len(seq);end=n-1-q;start=end+1-le
 if start<=0:return None
 cand=[]
 for j in range(start):
  e=j+le;v=e+d
  if v>=start or e>start:continue
  if seq[j:e]==seq[start:end+1]:cand.append((j,v,seq[v]))
 return (cand[-1] if last else cand[0]) if cand else None
raw=open(sys.argv[1],"rb").read();assert sha(raw)==EXPECTED_SHA
assert sha(open(sys.argv[2],"rb").read())==MODEL_SHA
assert sha(open(sys.argv[3],"rb").read())==TOK_SHA
rr=[json.loads(x) for x in raw.splitlines()];assert len(rr)==99
seal=rr[0];cal=rr[1];summ=rr[-1]
assert seal["stage"]=="seal" and seal["schema"]=="ar019h/generic-sequence-association/1"
assert seal["model_sha256"]==MODEL_SHA and seal["tokenizer_sha256"]==TOK_SHA and seal["S21_TEST_unopened"] is True
assert seal["train_articles"]==[0,2,3] and seal["heldout_articles"]==[1,4,5]
assert seal["max_q"]==20 and seal["ngram_lengths"]==[1,2,3,4] and seal["max_d"]==8
assert seal["only_next_BPE_labels_for_scalar_calibration"] is True
assert summ["stage"]=="summary" and summ["prefixes"]==96 and summ["native_input_steps"]==2843 and summ["configs"]==1512 and summ["S21_TEST_unopened"] is True
rows=rr[2:-1];assert len(rows)==96
assert collections.Counter(x["panel"] for x in rows)=={"train24":24,"strict24":24,"rephrase24":24,"extra8":8,"ordinary16":16}
prior={}
for s in open(sys.argv[4]):
 x=json.loads(s)
 if x["stage"]=="prefix":
  key=(x["panel"],x["article"],x["reverse"],x["swap"],x["side"])
  prior[key]=x
assert len(prior)==96
for r in rows:
 assert r["stage"]=="row" and r["native_reference_fast_exact"] is True and r["writer_lag_exact"] is True
 assert r["original_native_correct"]==(r["native_greedy"]==r["target"])
 assert r["candidate_correct"]==(r["candidate_token"]==r["target"])
 assert sha(pack(r["tokens"]))==r["prefix_sha256"]
 key=(r["panel"],r["article"],r["reverse"],r["swap"],r["side"])
 p=prior[key];assert (r["prefix_sha256"],r["target"],r["native_greedy"],r["text"])==(p["prefix_sha256"],p["target"],p["original_native_greedy"],p["text"])
 assert (r["chosen_q"],r["chosen_len"],r["chosen_d"],r["choose_last"])==(cal["chosen_q"],cal["chosen_len"],cal["chosen_d"],cal["choose_last"])
cs=[(q,le,d,last) for q in range(21) for le in range(1,5) for d in range(9) for last in (False,True)]
assert len(cs)==1512 and cal["stage"]=="calibration" and cal["configs_tested"]==len(cs)
train=[r for r in rows if r["panel"]=="train24"]
sc={}
for cfg in cs:
 hits=0;second=0;nonabst=0;pair=collections.defaultdict(dict)
 for r in train:
  found=match(r["tokens"],cfg)
  nonabst+=found is not None
  y=r["native_greedy"] if found is None else found[2]
  correct=(y==r["target"])
  hits+=correct;second+=correct and r["side"]!=int(r["reverse"])
  pair[r["article"],r["reverse"],r["swap"]][r["side"]]=correct
 assert len(pair)==12 and all(set(v)=={0,1} for v in pair.values())
 both=sum(all(v.values()) for v in pair.values())
 q,le,d,last=cfg
 sc[cfg]=(both,hits,second,nonabst,le,-d,-q,-int(last))
best=max(cs,key=lambda c:sc[c]);assert best==(cal["chosen_q"],cal["chosen_len"],cal["chosen_d"],cal["choose_last"])
assert tuple(cal[k] for k in ("train_reciprocal_episodes","train_correct","train_second_correct","train_nonabstain"))==sc[best][:4]
summary={}
for panel in ("train24","strict24","rephrase24","extra8","ordinary16"):
 group=[r for r in rows if r["panel"]==panel]
 for r in group:
  found=match(r["tokens"],best);pred=r["native_greedy"] if found is None else found[2]
  assert r["abstained"]==(found is None)
  assert r["candidate_token"]==pred
  assert r["matched_source_start"]==(found[0] if found else None)
  assert r["copied_source_step"]==(found[1] if found else None)
 counts={"n":len(group),"native_correct":sum(r["original_native_correct"] for r in group),"candidate_correct":sum(r["candidate_correct"] for r in group),"abstained":sum(r["abstained"] for r in group)}
 if panel in ("train24","strict24","rephrase24"):
  first=[r for r in group if r["side"]==int(r["reverse"])];second=[r for r in group if r["side"]!=int(r["reverse"])];assert len(first)==len(second)==12
  eps=collections.defaultdict(list)
  for r in group:eps[r["article"],r["reverse"],r["swap"]].append(r)
  recip=[k for k,v in eps.items() if all(r["candidate_correct"] for r in v)]
  counts.update({"first_correct":sum(r["candidate_correct"] for r in first),"second_correct":sum(r["candidate_correct"] for r in second),"reciprocal":len(recip),"reciprocal_identities":len({k[0] for k in recip})})
 summary[panel]=counts
qualified=summary["strict24"]["second_correct"]>=1 and summary["strict24"]["reciprocal"]>=3 and summary["strict24"]["reciprocal_identities"]>=2 and summary["rephrase24"]["reciprocal"]>=3 and summary["rephrase24"]["reciprocal_identities"]>=2 and summary["ordinary16"]["candidate_correct"]>=summary["ordinary16"]["native_correct"]
assert qualified
out={"schema":"ar019h/independent-token-binding-audit/1","receipt_sha256":EXPECTED_SHA,"model_sha256":MODEL_SHA,"tokenizer_sha256":TOK_SHA,"all_1512_training_configs_recomputed":True,"cross_receipt_96_native_inputs_verified":True,"all_96_decisions_recomputed":True,"integer_token_equality_only":True,"grammar_parser_not_used_by_operator":True,"native_engine_independently_reimplemented":False,"chosen":{"q":best[0],"ngram_len":best[1],"post_match_distance":best[2],"tie_last":best[3]},"panels":summary,"historical_fixture_only":True,"preregistered_fixture_gate_pass":qualified,"full_geometric_language_model_qualification":False}
with open(sys.argv[5],"w") as f:json.dump(out,f,indent=2,sort_keys=True);f.write("\n")
print(json.dumps(out,indent=2,sort_keys=True))
