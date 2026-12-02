#!/usr/bin/env python3
"""Read-only exact validation for the bounded S21b optimizer demonstration."""
import json,pathlib,hashlib
p=pathlib.Path(__file__).resolve().parent;e=p/'evidence'
r=[json.loads(s) for s in (e/'one-article.jsonl').read_text().splitlines()]
assert len(r)==13
assert r[0]['event']=='baseline'
assert (r[0]['grade']['articles'],r[0]['grade']['questions'])==(1,4)
assert (r[0]['grade']['reciprocal'],r[0]['grade']['rank1'],r[0]['grade']['top8'])==(0,0,3)
assert r[0]['grade']['mean_rank']==5.75
for arm in ['correct','exchanged','disabled']:
 a=[x for x in r if x.get('arm')==arm]
 assert len(a)==4 and [x['step'] for x in a]==[1,2,3,4]
 assert all(x['original_non_wq_wk_unchanged'] for x in a)
 assert all(x['grade']['articles']==1 and x['grade']['questions']==4 for x in a)
 assert all(x['grade']['reciprocal']==0 for x in a)
 assert all(x['parameter_changed_from_frozen']==(arm!='disabled') for x in a)
 assert all(x['prev_parameter_sha']!=x['next_parameter_sha'] for x in a if arm!='disabled')
 assert all(x['prev_parameter_sha']==x['next_parameter_sha'] and x['hinge']==0 for x in a if arm=='disabled')
 print(json.dumps({'arm':arm,'steps':4,'rank1':[x['grade']['rank1'] for x in a],
  'reciprocal':[x['grade']['reciprocal'] for x in a],
  'mean_rank':[x['grade']['mean_rank'] for x in a],
  'changed_weights':[x['parameter_changed_from_frozen'] for x in a],
  'whole_model_non_wq_wk_constant':True},sort_keys=True))
print(json.dumps({'original_frozen_mean_rank':r[0]['grade']['mean_rank'],
'one_article_only':True,'test_not_opened':True,
'evidence_sha256':hashlib.sha256((e/'one-article.jsonl').read_bytes()).hexdigest()},sort_keys=True))
