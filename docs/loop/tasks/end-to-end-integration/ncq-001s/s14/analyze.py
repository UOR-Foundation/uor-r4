#!/usr/bin/env python3
"""Verify one-time NCQ-001S.14 custody and the preregistered reciprocal metric."""
import hashlib,json,pathlib
p=pathlib.Path(__file__).resolve().parent/'evidence'
sha=lambda b:hashlib.sha256(b).hexdigest()
train=[json.loads(x) for x in (p/'train-dev.jsonl').read_text().splitlines()]
test=[json.loads(x) for x in (p/'test.jsonl').read_text().splitlines()]
bytes=(p/'TRAIN-DEV-LOCK.json').read_bytes()
seal=json.loads(bytes);seal_hash=sha(bytes)
assert (p/'TEST-OPENED.lock').read_text()==seal_hash
assert train[-1]['stage']=='train_dev_sealed'
assert train[-1]['manifest_sha']==seal_hash
assert test[-1]['stage']=='test_consumed' and test[-1]['manifest_sha']==seal_hash
assert len(train)==11 and len(test)==10 and len(seal['choices'])==6
assert (seal['train_articles'],seal['dev_articles'],seal['test_articles'])==(18,6,6)
assert seal['schema']=='ncq001s14/1'
assert seal['roster_sha']==train[-1]['roster_sha']
assert seal['test_text_sha']==train[-1]['test_text_sha']==test[-1]['test_text_sha']
assert set((c['seed'],c['arm']) for c in seal['choices'])=={(s,a) for s in [11,23,37] for a in ['aligned','exchanged']}
assert all(c['epoch'] in [0,1,2,4,8,16] for c in seal['choices'])
for row in train:
 if row.get('split')=='dev':
  assert row['grade']['questions']==12 and row['grade']['articles']==6
for row in test:
 if row.get('split')!='test':continue
 assert (row['grade']['questions'],row['grade']['articles'])==(12,6)
 assert row['grade']['reciprocal']<=min(row['grade']['margin_a_positive'],row['grade']['margin_b_positive'])
 if row['arm'] in ['aligned','exchanged']:
  c=next(c for c in seal['choices'] if c['arm']==row['arm'] and c['seed']==row['seed'])
  assert c['epoch']==row['epoch']
  assert row['question_blind']['reciprocal']==0
  assert c['dev']['reciprocal']==next(r['grade']['reciprocal'] for r in train if r.get('split')=='dev' and r['arm']==c['arm'] and r['seed']==c['seed'])
for arm in ['raw','delta','pre','aligned','exchanged']:
 rows=[x for x in test if x.get('arm')==arm and x.get('split')=='test']
 dev=[x for x in train if x.get('arm')==arm and x.get('split')=='dev']
 assert len(rows)==(3 if arm in ('aligned','exchanged') else 1)
 print(json.dumps({
  'arm':arm,'variants':len(rows),'articles_per_variant':6,'questions_per_variant':12,
  'dev_reciprocal':[x['grade']['reciprocal'] for x in dev],
  'test_reciprocal':[x['grade']['reciprocal'] for x in rows],
  'test_top8':[x['grade']['top8'] for x in rows],
  'test_top1':[x['grade']['top1'] for x in rows],
  'test_mean_rank':[round(x['grade']['mean_rank'],3) for x in rows],
  'test_question_blind_reciprocal':[x['question_blind']['reciprocal'] for x in rows if 'question_blind' in x],
  'selected_epochs':[x.get('epoch',0) for x in rows],
  'train_dev_seal_sha256':seal_hash,'test_open_count':1
 },sort_keys=True))
