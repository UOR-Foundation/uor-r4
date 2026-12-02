#!/usr/bin/env python3
"""S31 read-only posthoc per-cue and source-order audit. No refit or TEST reopening."""
from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
from collections import Counter
import json
ROOT=Path(__file__).resolve().parent
p=spec_from_file_location('s31verify',ROOT/'verify.py')
m=module_from_spec(p);p.loader.exec_module(m)
locked=json.loads((ROOT/'evidence/DEV-LOCK.json').read_text())
original=json.loads((ROOT.parent/'s29/evidence/DEV-LOCK.json').read_text())['gates']
delta=json.loads((ROOT.parent/'s30/evidence/DEV-LOCK.json').read_text())['delta_gates']
rows=[json.loads(s) for s in (ROOT.parent/'s29/evidence/native56.jsonl').read_text().splitlines()]
families=[
  ('right',locked['right_gates']),('left',locked['left_gates']),
  ('wrong_lag',locked['wrong_lag_gates']),
  ('absolute_locked',original),('delta_locked',delta)
]
answer={}
for split,subset in [('TRAIN',[r for r in rows if r['article']<4]),
                     ('DEV',[r for r in rows if r['article']==4]),
                     ('POSTHOC_TRANSFER',[r for r in rows if r['article']>=5])]:
    answer[split]={}
    for mode,gates in families:
        clazz={}
        for k,g in enumerate(gates):
            c=Counter()
            order={}
            for row in subset:
                for _,x,truth in m.examples(row,mode):
                    detected=m.v.gate(g,x)
                    target=truth==k
                    key='TP' if detected and target else 'FP' if detected else 'FN' if target else 'TN'
                    c[key]+=1
                    if target:
                        group='reversed' if row['reversed'] else 'forward'
                        tally=order.setdefault(group,Counter())
                        tally['positive']+=1
                        tally['recognized']+=int(detected)
            clazz[g['class']]={
             'TP':c['TP'],'FP':c['FP'],'FN':c['FN'],'TN':c['TN'],
             'by_source_fact_order':{name:dict(val) for name,val in sorted(order.items())}
            }
        records=[m.run(row,mode,locked['right_gates'],locked['left_gates'],locked['wrong_lag_gates'],
                       original,delta) for row in subset]
        answer[split][mode]={
            'events_exact':sum(x['events_exact'] for x in records),
            'stored_two_and_query':sum(x['stored']==2 and x['query_found'] for x in records),
            'conflicts':sum(x['conflicts'] for x in records),
            'questions':len(records),
            'classes':clazz
        }
answer['qualification']='Posthoc explanatory analysis only, no parameter or threshold change.'
answer['S21_original_test_opened']=False
answer['S31_transfer_sha']=m.v.sha((ROOT/'evidence/TRANSFER-ONCE.jsonl').read_bytes())
print(json.dumps(answer,indent=2,sort_keys=True))
