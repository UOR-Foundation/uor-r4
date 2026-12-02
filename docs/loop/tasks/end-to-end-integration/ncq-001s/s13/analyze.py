#!/usr/bin/env python3
"""Validation of the immutable prospective experiment receipts; never runs test."""
import hashlib,json,pathlib,statistics
e=pathlib.Path(__file__).resolve().parent/'evidence'
sha=lambda b:hashlib.sha256(b).hexdigest()
train=[json.loads(x) for x in (e/'train-dev.jsonl').read_text().splitlines()]
test=[json.loads(x) for x in (e/'test.jsonl').read_text().splitlines()]
seal_bytes=(e/'TRAIN-DEV-LOCK.json').read_bytes()
seal=json.loads(seal_bytes)
sha_lock=sha(seal_bytes)
assert (e/'TEST-OPENED.lock').read_text()==sha_lock
assert train[-1]['stage']=='locked'
assert train[-1]['manifest_sha']==sha_lock
assert test[-1]['stage']=='test_consumed'
assert test[-1]['manifest_sha']==sha_lock
assert test[-1]['test_text_sha']==seal['test_text_sha']==train[-1]['test_text_sha']
assert len(seal['choices'])==6 and len(train)==9 and len(test)==8
assert (seal['train_articles'],seal['dev_articles'],seal['test_articles'])==(18,6,6)
assert set((c['seed'],c['arm']) for c in seal['choices'])=={(seed,arm) for seed in [11,23,37] for arm in ['aligned','exchanged']}
assert all(c['epoch'] in [0,1,2,4,8,16] for c in seal['choices'])
grade=lambda obj:obj['grade']
assert sum(r.get('split')=='dev' and r.get('arm')!='frozen' for r in train)==6
assert test[0]['arm']=='frozen' and test[0]['split']=='test' and test[-1]['stage']=='test_consumed'
for t in test[1:-1]:
 assert t['split']=='test' and t['grade']['n']==12
 c=next(c for c in seal['choices'] if c['seed']==t['seed'] and c['arm']==t['arm'])
 assert t['epoch']==c['epoch']
 r=next(r for r in train if r['split']=='dev' and r['arm']==t['arm'] and r['seed']==t['seed'])
 assert r['selected_epoch']==t['epoch'] and r['grade']['top8']==c['dev_top8'] and r['grade']['both_reciprocal']==c['dev_both']
assert test[0]['grade']['n']==12
assert all(r['grade']['both_reciprocal']==0 for r in test[:-1])
for arm in ['frozen','aligned','exchanged']:
 tr=[x for x in test[:-1] if x['arm']==arm]
 dv=[x for x in train if x.get('split')=='dev' and x.get('arm')==arm]
 print(json.dumps({
  'arm':arm, 'test_variants':len(tr),
  'train_dev_selected_epochs': sorted({x.get('selected_epoch',0) for x in dv}),
  'test_top8': [x['grade']['top8'] for x in tr],
  'test_top1':[x['grade']['first'] for x in tr],
  'test_reciprocal_both':[x['grade']['both_reciprocal'] for x in tr],
  'test_mean_rank':[round(x['grade']['mean_rank'],4) for x in tr],
  'test_question_blind_top1':[x['question_blind_control']['first'] for x in tr if 'question_blind_control' in x],
  'test_question_blind_reciprocal':[x['question_blind_control']['both_reciprocal'] for x in tr if 'question_blind_control' in x],
  'test_denominator_per_variant':12,
  'test_articles':6, 'test_was_opened_once':True,
  'sealed_train_manifest_sha256':sha_lock},sort_keys=True))
