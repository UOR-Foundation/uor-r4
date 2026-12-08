#!/usr/bin/env python3
"""Retrospective confusion/position audit. Does not refit gates or reopen TEST."""
from pathlib import Path
from collections import Counter
from importlib.util import module_from_spec,spec_from_file_location
import json
root=Path(__file__).resolve().parent
spec=spec_from_file_location("verify",root/"verify.py")
v=module_from_spec(spec);spec.loader.exec_module(v)
rows=[json.loads(x) for x in (root/"evidence/native56.jsonl").read_text().splitlines()]
locked=json.loads((root/"evidence/DEV-LOCK.json").read_text())
transfer=json.loads((root/"evidence/TRANSFER-ONCE.jsonl").read_text())
assert transfer["locked_sha"]==v.sha((root/"evidence/DEV-LOCK.json").read_bytes())
gates=locked["gates"]
out={}
for name,subset in (("TRAIN",[r for r in rows if r["article"]<4]),
                    ("DEV",[r for r in rows if r["article"]==4]),
                    ("POSTHOC_TRANSFER",[r for r in rows if r["article"]>=5])):
    classes={}
    for k,g in enumerate(gates):
        counter=Counter()
        by_order={}
        for r in subset:
            for step,n,truth in v.features(r):
                pred=v.gate(g,n)
                expected=truth==k
                label=("TP" if pred and expected else "FP" if pred else "FN" if expected else "TN")
                counter[label]+=1
                if expected:
                    order="reverse" if r["reversed"] else "forward"
                    part=by_order.setdefault(order,Counter())
                    part["positive_cue_count"]+=1
                    part["recognized"]+=int(pred)
        classes[g["class"]]={"TP":counter["TP"],"FP":counter["FP"],
                            "FN":counter["FN"],"TN":counter["TN"],
                            "by_source_fact_order":{o:dict(c) for o,c in sorted(by_order.items())}}
    exact=sum(v.run(r,"learned",gates)["events_exact"] for r in subset)
    out[name]={"prompts":len(subset),"exact_full_event_sequences":exact,"classes":classes}
out["interpretation"]="Posthoc descriptive localization only; no parameter or DEV threshold change"
out["transfer_sha"]=v.sha((root/"evidence/TRANSFER-ONCE.jsonl").read_bytes())
out["original_S21_TEST_unopened"]=True
print(json.dumps(out,sort_keys=True,indent=2))
