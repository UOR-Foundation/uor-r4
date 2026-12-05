#!/usr/bin/env python3
"""Saved-only prospective identity/syntax stress verifier, independent BPE byte-level decode.
This does NOT reimplement the native model, only the frozen input and generic association.
"""
import json,hashlib,collections,sys
RECEIPT_SHA="c3d83fbe197c18258efd8ad5d6e4862bd8c4d70f48b6954501e5b5c8c0eee8b7"
MODEL_SHA="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKEN_SHA="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
NOVEL=[("Helena","Marvin","stone","cup"),("Saskia","Timothy","book","rope"),("Beatrice","Nolan","pencil","apple"),("Fiona","Roderick","flower","candle")]
PANELS=["original","alternate_question","different_predicate","distractor_before","distractor_middle"]
def sha(b):return hashlib.sha256(b).hexdigest()
def pack(ids):return b"".join(int(i).to_bytes(2,"little") for i in ids)
def lookup(seq):
 q,le,d=8,3,2;n=len(seq);end=n-1-q;start=end+1-le
 if start<=0:return None
 for j in range(start):
  e=j+le;v=e+d
  if v<start and e<=start and seq[j:e]==seq[start:end+1]:return (j,v,seq[v])
 return None
# Independent reconstruction of original GPT-2 byte-level inverse BPE alphabet.
bs=list(range(33,127))+list(range(161,173))+list(range(174,256));cs=bs[:];next_code=256
for b in range(256):
 if b not in bs:bs.append(b);cs.append(next_code);next_code+=1
inv={chr(code):b for b,code in zip(bs,cs)}
def decoded(seq,by_id):
 out=bytearray()
 for i in seq:
  p=by_id[i]
  if p.startswith("<|") and p.endswith("|>"):
   out.extend(p.encode("utf8"));continue
  out.extend(inv[c] for c in p)
 return bytes(out).decode("utf8")
def expected_text(article,rev,swap,side,panel):
 a,b,v,w=NOVEL[article];names=[a,b];values=[v,w]
 pred="found" if panel=="different_predicate" else "carried"
 first=f"{a} {pred} the {values[int(swap)]}.";second=f"{b} {pred} the {values[1^int(swap)]}."
 f,f2=(second,first) if rev else (first,second)
 source={"distractor_before":f"Iris carried the map. {f} {f2}","distractor_middle":f"{f} Iris carried the map. {f2}"}.get(panel,f"{f} {f2}")
 question={"alternate_question":f"Which object did {names[side]} carry?","different_predicate":f"What did {names[side]} find?"}.get(panel,f"What did {names[side]} carry?")
 return f"{source} {question}"
raw=open(sys.argv[1],"rb").read();assert sha(raw)==RECEIPT_SHA
assert sha(open(sys.argv[2],"rb").read())==MODEL_SHA
raw_tokenizer=open(sys.argv[3],"rb").read();assert sha(raw_tokenizer)==TOKEN_SHA
vocab=json.loads(raw_tokenizer)["model"]["vocab"];by_id={i:s for s,i in vocab.items()};assert len(by_id)==len(vocab)
rows=[json.loads(x) for x in raw.splitlines()];assert len(rows)==166
seal=rows[0];assert seal["stage"]=="seal" and seal["schema"]=="ar019i/novel-template-stress/1"
assert seal["model_sha256"]==MODEL_SHA and seal["tokenizer_sha256"]==TOKEN_SHA
assert seal["fixture_actor_value_pairs"]==[list(x) for x in NOVEL] and seal["panels"]==PANELS
assert seal["locked_config"]=={"q":8,"len":3,"d":2,"last":False} and seal["no_new_training"] is True and seal["S21_TEST_unopened"] is True
elig=rows[1:5];accepted=[]
for i,e in enumerate(elig):
 assert e["stage"]=="eligibility" and e["article"]==i and e["actors"]==list(NOVEL[i][:2]) and e["values"]==list(NOVEL[i][2:]) and e["no_substitution"] is True
 expected=[[vocab.get("Ġ"+v)] for v in NOVEL[i][2:]]
 if all(y[0] is not None for y in expected):
  assert e["value0_tokens"]==expected[0] and e["value1_tokens"]==expected[1] and e["accepted"] is True
 else:
  assert e["accepted"] is False
 if e["accepted"]:accepted.append(i)
assert accepted==[0,1,2,3]
rr=rows[5:-1];assert len(rr)==160
seen=set();panel_counts={}
for panel in PANELS:
 local=[]
 for article in accepted:
  for rev in [False,True]:
   for swap in [False,True]:
    for side in [0,1]:
     matchrow=[r for r in rr if (r["panel"],r["article"],r["reverse"],r["swap"],r["side"])==(panel,article,rev,swap,side)]
     assert len(matchrow)==1
     r=matchrow[0];key=(panel,article,rev,swap,side);assert key not in seen;seen.add(key)
     assert r["text"]==expected_text(article,rev,swap,side,panel)
     assert r["native_reference_fast_exact"] is True and r["writer_lag_exact"] is True
     assert sha(pack(r["tokens"]))==r["prefix_sha256"]
     assert decoded(r["tokens"],by_id)=="<|bos|>User: "+r["text"]+"\nAssistant:"
     v=NOVEL[article][2+ (side^int(swap))]
     assert vocab.get("Ġ"+v)==r["target"]
     assert r["original_native_correct"]==(r["native_greedy"]==r["target"])
     assert (r["chosen_q"],r["chosen_len"],r["chosen_d"],r["choose_last"])==(8,3,2,False)
     res=lookup(r["tokens"]);out=r["native_greedy"] if res is None else res[2]
     assert r["candidate_token"]==out and r["candidate_correct"]==(out==r["target"])
     assert r["abstained"]==(res is None)
     assert r["matched_source_start"]==(res[0] if res else None)
     assert r["copied_source_step"]==(res[1] if res else None)
     local.append(r)
 assert len(local)==8*len(accepted)
 episodes=collections.defaultdict(list)
 for r in local:episodes[(r["article"],r["reverse"],r["swap"])].append(r)
 assert len(episodes)==16 and all(len(e)==2 for e in episodes.values())
 summary={"panel":panel,"n":len(local),"candidate_correct":sum(r["candidate_correct"] for r in local),"original_greedy_correct":sum(r["original_native_correct"] for r in local),"first_correct":sum(r["candidate_correct"] for r in local if r["side"]==int(r["reverse"])),"second_correct":sum(r["candidate_correct"] for r in local if r["side"]!=int(r["reverse"])),"reciprocal":sum(all(z["candidate_correct"] for z in ep) for ep in episodes.values()),"reciprocal_opportunities":len(episodes)}
 panel_counts[panel]=summary
 assert summary["candidate_correct"]==32 and summary["second_correct"]==16 and summary["reciprocal"]==16
summ=rows[-1];assert summ["stage"]=="summary" and summ["accepted_articles"]==accepted and summ["rejected_articles"]==[] and summ["native_prefixes"]==160
assert summ["native_steps"]==sum(len(r["tokens"]) for r in rr)
assert summ["panels"]==[panel_counts[p] for p in PANELS]
assert summ["model_unchanged"] is True and summ["S21_TEST_unopened"] is True and summ["locked_global_parameters"] is True
result={"schema":"ar019i/independent-prospective-stress-audit/1","native_receipt_sha256":RECEIPT_SHA,"model_sha256":MODEL_SHA,"tokenizer_sha256":TOKEN_SHA,"eligible_articles":accepted,"rejected_articles":[],"original_input_text_independently_reconstructed":True,"original_bytelevel_BPE_decoding_independently_reproduced":True,"one_BPE_target_identity_independently_verified":True,"raw_token_ngram_pointer_independently_reproduced":True,"model_forward_independently_reimplemented":False,"native_prefixes":160,"native_input_steps":summ["native_steps"],"panel_results":[panel_counts[p] for p in PANELS],"all_preregistered_fixture_gates_passed":True,"general_language_model_qualified":False}
with open(sys.argv[4],"w") as f:json.dump(result,f,indent=2,sort_keys=True);f.write("\n")
print(json.dumps(result,indent=2,sort_keys=True))
