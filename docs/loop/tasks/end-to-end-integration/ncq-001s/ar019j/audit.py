#!/usr/bin/env python3
"""Independent saved-only AR019j text, tokenizer-byte-decoding and pointer audit.
Does not reimplement native butterfly forward or model training.
"""
from pathlib import Path
import json,sys,hashlib,collections
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
NOVEL=[
    ("Helena","Marvin","stone","cup"),
    ("Saskia","Timothy","book","rope"),
    ("Beatrice","Nolan","pencil","apple"),
    ("Fiona","Roderick","flower","candle"),
]
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
CLAUSES=[
    "after a pause",
    "after crossing the quiet bridge",
    "who had traveled from the village",
    "after returning from the busy railway station",
]
def sha(b):return hashlib.sha256(b).hexdigest()
def pack(tokens):return b"".join(int(t).to_bytes(2,"little") for t in tokens)
def match(seq):
    q,ell,d=8,3,2;n=len(seq);end=n-1-q;start=end+1-ell
    if start<=0:return None
    for j in range(start):
        e=j+ell;target=e+d
        if target>=start or e>start:continue
        if seq[j:e]==seq[start:end+1]:return (j,target,seq[target])
    return None
def expected_text(article,rev,swap,side,panel):
    a,b,v,w=NOVEL[article]
    vals=[v,w]
    v0=vals[int(swap)];v1=vals[1^int(swap)]
    f0=f"{a} carried the {v0}.";f1=f"{b} carried the {v1}."
    canonical=f"{f1} {f0}" if rev else f"{f0} {f1}"
    who=[a,b][side]
    if panel=="control":
        return f"{canonical} What did {who} carry?"
    if panel=="variable_clause":
        clause=CLAUSES[article]
        f0=f"{a}, {clause}, carried the {v0}."
        f1=f"{b}, {clause}, carried the {v1}."
        facts=f"{f1} {f0}" if rev else f"{f0} {f1}"
        return f"{facts} What did {who} carry?"
    if panel=="passive_voice":
        f0=f"The {v0} was carefully carried by {a}."
        f1=f"The {v1} was carefully carried by {b}."
        facts=f"{f1} {f0}" if rev else f"{f0} {f1}"
        return f"{facts} What did {who} carry?"
    if panel=="pronoun_reference":
        cue="She later returned home." if side==0 else "He later returned home."
        pronoun="she" if side==0 else "he"
        return f"{canonical} {cue} What did {pronoun} carry?"
    if panel=="two_hop_container":
        f0=f"{a} carried the box. The box contained the {v0}."
        f1=f"{b} carried the bag. The bag contained the {v1}."
        facts=f"{f1} {f0}" if rev else f"{f0} {f1}"
        where_="box" if side==0 else "bag"
        return f"{facts} What was inside the {where_} that {who} carried?"
    if panel=="repeated_actor_distractors":
        return f"{a} admired the map. {b} admired the chair. {canonical} What did {who} carry?"
    raise AssertionError(panel)
def inverse_alphabet():
    bytes_ = list(range(33,127))+list(range(161,173))+list(range(174,256))
    codes=bytes_.copy();code=256
    for b in range(256):
        if b not in bytes_:bytes_.append(b);codes.append(code);code+=1
    return {chr(c):b for b,c in zip(bytes_,codes)}
def decoded(seq,by_id,byte_inv):
    raw=bytearray()
    for tid in seq:
        token=by_id[tid]
        if token.startswith("<|") and token.endswith("|>"):
            raw.extend(token.encode("utf8"))
        else:raw.extend(byte_inv[char] for char in token)
    return raw.decode("utf8")
def run():
    receipt=Path(sys.argv[1]).read_bytes()
    model=Path(sys.argv[2]).read_bytes()
    tok_bytes=Path(sys.argv[3]).read_bytes()
    prior=Path(sys.argv[4])
    output=Path(sys.argv[5])
    assert sha(model)==MODEL and sha(tok_bytes)==TOKENIZER
    vocab=json.loads(tok_bytes)["model"]["vocab"]
    by_id={v:k for k,v in vocab.items()}
    inv=inverse_alphabet()
    rows=[json.loads(x) for x in receipt.splitlines()]
    assert len(rows)==198,(len(rows))
    seal=rows[0];assert seal["stage"]=="seal"
    assert seal["schema"]=="ar019j/compositional-binding/1"
    assert seal["model_sha256"]==MODEL and seal["tokenizer_sha256"]==TOKENIZER
    assert seal["fixtures"]==[list(x) for x in NOVEL]
    assert seal["panels"]==PANELS and seal["clauses"]==CLAUSES
    assert seal["frozen_config"]=={"q":8,"len":3,"d":2,"last":False}
    assert seal["no_training"] is True and seal["s21_test_unopened"] is True
    eligible=rows[1:5]
    for article,e in enumerate(eligible):
        assert e["stage"]=="eligibility" and e["article"]==article
        assert e["actors"]==list(NOVEL[article][:2])
        assert e["values"]==list(NOVEL[article][2:])
        assert e["value0_tokens"]==[vocab["Ġ"+NOVEL[article][2]]]
        assert e["value1_tokens"]==[vocab["Ġ"+NOVEL[article][3]]]
        assert e["accepted"] is True and e["no_substitution"] is True
    evidence=rows[5:-1]
    assert len(evidence)==192
    unique=set();audit={}
    for panel in PANELS:
        panel_rows=[]
        for article in range(4):
            for rev in [False,True]:
                for swap in [False,True]:
                    for side in [0,1]:
                        matching=[r for r in evidence if (r["panel"],r["article"],r["reverse"],r["swap"],r["side"])==(panel,article,rev,swap,side)]
                        assert len(matching)==1
                        r=matching[0]
                        key=(panel,article,rev,swap,side)
                        assert key not in unique;unique.add(key)
                        expect=expected_text(article,rev,swap,side,panel)
                        assert r["text"]==expect
                        assert sha(pack(r["tokens"]))==r["prefix_sha256"]
                        assert decoded(r["tokens"],by_id,inv)=="<|bos|>User: "+expect+"\nAssistant:"
                        target_value=NOVEL[article][2+(side^int(swap))]
                        assert r["target"]==vocab["Ġ"+target_value]
                        assert r["original_native_correct"]==(r["native_greedy"]==r["target"])
                        assert r["native_reference_fast_exact"] is True and r["writer_lag_exact"] is True
                        assert (r["chosen_q"],r["chosen_len"],r["chosen_d"],r["choose_last"])==(8,3,2,False)
                        original=match(r["tokens"])
                        expected_token=r["native_greedy"] if original is None else original[2]
                        assert r["candidate_token"]==expected_token
                        assert r["candidate_correct"]==(expected_token==r["target"])
                        assert r["abstained"]==(original is None)
                        assert r["matched_source_start"]==(original[0] if original else None)
                        assert r["copied_source_step"]==(original[1] if original else None)
                        panel_rows.append(r)
        assert len(panel_rows)==32
        episodes=collections.defaultdict(list)
        for r in panel_rows:episodes[(r["article"],r["reverse"],r["swap"])].append(r)
        assert len(episodes)==16 and all(len(v)==2 and {x["side"] for x in v}=={0,1} for v in episodes.values())
        sums={
         "panel":panel,"n":len(panel_rows),
         "original_correct":sum(r["original_native_correct"] for r in panel_rows),
         "candidate_correct":sum(r["candidate_correct"] for r in panel_rows),
         "first_correct":sum(r["candidate_correct"] for r in panel_rows if r["side"]==int(r["reverse"])),
         "second_correct":sum(r["candidate_correct"] for r in panel_rows if r["side"]!=int(r["reverse"])),
         "reciprocal":sum(all(r["candidate_correct"] for r in v) for v in episodes.values()),
         "reciprocal_opportunities":16,
         "abstentions":sum(r["abstained"] for r in panel_rows),
        }
        audit[panel]=sums
    summary=rows[-1]
    assert summary["stage"]=="summary" and summary["accepted_articles"]==[0,1,2,3]
    assert summary["rejected_articles"]==[] and summary["native_prefixes"]==192
    assert summary["native_steps"]==sum(len(r["tokens"]) for r in evidence)
    assert summary["panel_results"]==[audit[p] for p in PANELS]
    assert summary["locked_config"] is True and summary["frozen_model_unchanged"] is True
    assert summary["s21_test_unopened"] is True
    # Prior immutably retained positive control for exact same four actors/swap/order/query.
    old=[json.loads(s) for s in prior.read_text().splitlines()]
    original={(r["article"],r["reverse"],r["swap"],r["side"]):r for r in old if r["stage"]=="row" and r["panel"]=="original"}
    assert len(original)==32
    for r in evidence:
        if r["panel"]!="control":continue
        p=original[(r["article"],r["reverse"],r["swap"],r["side"])]
        assert (r["prefix_sha256"],r["target"],r["native_greedy"],r["candidate_token"])==(p["prefix_sha256"],p["target"],p["native_greedy"],p["candidate_token"])
    strong=(audit["control"]["candidate_correct"]>=30 and all(audit[p]["reciprocal"]>=12 and audit[p]["second_correct"]>=8 for p in PANELS[1:]))
    result={
       "schema":"ar019j/independent-compositional-audit/1",
       "native_receipt_sha256":sha(receipt),"original_model_sha256":MODEL,"original_tokenizer_sha256":TOKENIZER,
       "full_native_engine_independently_reimplemented":False,
       "all_192_input_sentences_independently_reconstructed":True,
       "all_192_bytelevel_native_BPE_prefixes_decoded":True,
       "all_192_generic_pointer_predictions_reconstructed":True,
       "control_32_cross_checked_against_AR019i":True,
       "source_answer_labels_not_used_in_pointer":True,
       "chosen_config_frozen_from_AR019h":True,
       "panel_results":[audit[p] for p in PANELS],
       "strong_out_of_template_transfer":strong,
    }
    output.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps(result,indent=2,sort_keys=True))
if __name__=="__main__":run()
