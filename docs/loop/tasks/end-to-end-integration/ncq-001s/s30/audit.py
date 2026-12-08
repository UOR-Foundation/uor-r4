#!/usr/bin/env python3
"""Read-only posthoc feature-family error stratification. No training or retuning."""
from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
from collections import Counter
import json
BASE=Path(__file__).resolve().parent
sp=spec_from_file_location('verify_s30',BASE/'verify.py')
m=module_from_spec(sp);sp.loader.exec_module(m)
lock=json.loads((BASE/'evidence/DEV-LOCK.json').read_text())
absolute=json.loads((BASE.parent/'s29/evidence/DEV-LOCK.json').read_text())['gates']
rows=[json.loads(x) for x in (BASE.parent/'s29/evidence/native56.jsonl').read_text().splitlines()]
result={}
for split,predicate in (('TRAIN',lambda r:r['article']<4),
                        ('DEV',lambda r:r['article']==4),
                        ('POSTHOC_TRANSFER',lambda r:r['article']>=5)):
    items=[r for r in rows if predicate(r)]
    result[split]={}
    for family,gates,feature in (('delta',lock['delta_gates'],'delta'),
                                 ('lag2',lock['lag2_gates'],'lag2'),
                                 ('absolute_locked',absolute,'absolute_locked')):
        classes={}
        for i,g in enumerate(gates):
            c=Counter();byorder={}
            for r in items:
                for t,n,label in m.features(r,feature):
                    guess=m.v.gate(g,n)
                    true=label==i
                    cat='TP' if guess and true else 'FP' if guess else 'FN' if true else 'TN'
                    c[cat]+=1
                    if true:
                        order='reversed' if r['reversed'] else 'forward'
                        d=byorder.setdefault(order,Counter())
                        d['positive']+=1;d['recognized']+=int(guess)
            classes[g['class']]={'TP':c['TP'],'FP':c['FP'],'FN':c['FN'],'TN':c['TN'],
                                 'by_order':{k:dict(v) for k,v in sorted(byorder.items())}}
        result[split][family]={'classes':classes,
            'full_event_sequence_count':sum(m.run(r,family,lock['delta_gates'],lock['lag2_gates'],absolute)['events_exact'] for r in items),
            'prompts':len(items)}
result['interpretation']='Posthoc error audit only; locked parameters unchanged; not fresh held-out evidence.'
result['original_S21_TEST_unopened']=True
print(json.dumps(result,indent=2,sort_keys=True))
