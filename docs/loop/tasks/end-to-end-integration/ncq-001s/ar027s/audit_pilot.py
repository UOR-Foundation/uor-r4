#!/usr/bin/env python3
"""Saved-only original UORBFY04 TRAIN lexical pilot audit, no BPTT replay.
Independent factor inventory, paired control, causal writer steps and counters.
"""
from pathlib import Path
from collections import Counter,defaultdict
import hashlib,itertools,json,sys,statistics
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(v,m):
 if not v:raise AssertionError(m)
def audit(path):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 need(Counter(x['stage'] for x in rows)=={
  'seal':1,'identity_parity':1,'AR027S_PILOT_ORIGINAL_BPE':72,
  'AR027S_PILOT_COMPLETE':1},'native original pilot census')
 seal=rows[0];end=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
   seal['original_tokenizer_sha256']==TOK and
   seal['cross_plane_variant']=='ring1' and
   seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
   and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
   'original frozen input split and no sealed TEST')
 need(end['examples']==36 and end['original_BPE_gradients']==72 and
  end['original_model_frozen'] and end['no_model_promotion'] and
  end['source_labels_posthoc_only'] and end['S21_TEST_unopened'],
  'no training or source oracle / frozen exit')
 records=[x for x in rows if x['stage']=='AR027S_PILOT_ORIGINAL_BPE']
 cases={}
 for x in records:
  key=(x['actor_pair_article'],x['value_pair_article'],x['reverse'],
    x['swap'],x['side'],x['wrong_target'])
  need(key not in cases,'unique pilot factor cell')
  need(x['actor_pair_article'] in (0,2,3) and
    x['value_pair_article'] in (0,2,3),'TRAIN lexical pool only')
  need(x['reverse']==x['swap'],'preregistered small-budget paired order/swap')
  need(x['no_source_label_gradient'],'original next-BPE only')
  need(x['source_writer_steps']==[s-1 for s in x['source_value_steps']] and
    x['source_value_steps'][0]!=x['source_value_steps'][1]
    and all(s>=4 for s in x['source_value_steps']),
    'original writer-lag physical causal actor sources')
  need(x['actual_target']==x['original_target'] if not x['wrong_target']
       else x['actual_target']!=x['original_target'],'true vs wrong native BPE')
  need(1<=x['native_positive_support']<=8 and x['native_nonzero_dz']<=8,
       'native sparsemax original finite support')
  need(len(x['original_native_actor_QK_scores'])==2,'actual two source QK scores')
  need(len(x['prompt_sha256'])==len(x['prefix_sha256'])==64,
       'exact encoded training prompt hash')
  cases[key]=x
 expected={(ap,vp,rev,rev,side,wrong) for ap,vp in
  itertools.product((0,2,3),repeat=2) for rev,side,wrong
  in itertools.product((False,True),repeat=3)}
 need(set(cases)==expected,'no 3x3x2x2x2 balanced TRAIN pilot holes')
 pair_cases=0;controls=0
 for ap,vp,rev,side in itertools.product((0,2,3),(0,2,3),(False,True),(0,1)):
  c=cases[(ap,vp,rev,rev,side,False)]
  w=cases[(ap,vp,rev,rev,side,True)]
  need(c['prefix_sha256']==w['prefix_sha256'] and
    c['prompt_sha256']==w['prompt_sha256'] and
    c['source_value_steps']==w['source_value_steps'] and
    c['source_writer_steps']==w['source_writer_steps'] and
    c['original_native_actor_QK_scores']==w['original_native_actor_QK_scores'] and
    c['native_positive_support']==w['native_positive_support'],
    'identical input frozen native QK and forward selection correct/wrong')
  need(c['actual_target']!=w['actual_target'],'actual wrong token differs')
  pair_cases+=1
 for ap,vp,rev,wrong in itertools.product((0,2,3),(0,2,3),(False,True),(False,True)):
  x=cases[(ap,vp,rev,rev,0,wrong)]
  y=cases[(ap,vp,rev,rev,1,wrong)]
  need(x['source_value_steps']==y['source_value_steps'] and
    x['source_writer_steps']==y['source_writer_steps'],
    'same passage source positions across queried actor side')
  if not wrong:need(x['actual_target']!=y['actual_target'],'distinct actor values')
  controls+=1
 report={}
 for wrong in (False,True):
  sub=[x for x in records if x['wrong_target']==wrong]
  report['wrong_BPE' if wrong else 'true_BPE']={
    'cases':len(sub),
    'total_original_masked_BPE_loss':sum(x['loss_original_masked_next_BPE'] for x in sub),
    'support1':sum(x['native_positive_support']==1 for x in sub),
    'support2plus':sum(x['native_positive_support']>=2 for x in sub),
    'nonzero_score_gradient_cases':sum(x['native_nonzero_dz']>0 for x in sub),
    'nonzero_query_score_gradient_cases':sum(x['native_q_product_post_nonzero']>0 for x in sub),
    'nonzero_key_score_gradient_cases':sum(x['native_k_product_post_nonzero']>0 for x in sub),
    'true_queried_actor_QK_direction_positive':sum(
      (x['original_native_actor_QK_scores'][0]-x['original_native_actor_QK_scores'][1])*
      (1 if x['side']==0 else -1)>0 for x in sub)
   }
 bypair={}
 for ap,vp in itertools.product((0,2,3),repeat=2):
  sub=[x for x in records if x['actor_pair_article']==ap
     and x['value_pair_article']==vp and not x['wrong_target']]
  bypair[f'actorpair{ap}_valuepair{vp}']={
    'cases':len(sub),
    'queried_actor_QK_positive':sum(
      (x['original_native_actor_QK_scores'][0]-x['original_native_actor_QK_scores'][1])*
      (1 if x['side']==0 else -1)>0 for x in sub),
    'native_relative_score_gradient_nonzero':sum(x['native_nonzero_dz']>0 for x in sub)
  }
 need(pair_cases==36 and controls==36,'fully paired right/wrong and actor questions')
 return {'raw_sha256':hashlib.sha256(raw).hexdigest(),
  'records':len(rows),'original_train_examples':pair_cases,
  'original_native_BPE_gradients':len(records),'original_actor_question_comparisons':controls,
  'metrics':report,'lexical_pair_grid':bypair,'no_source_oracle':True}
if __name__=='__main__':
 need(len(sys.argv)==2,'usage audit_pilot.py native-pilot.jsonl')
 print(json.dumps({'schema':'ar027s/original-native-lexical-gradient-pilot/1',
  'status':'PASS','scope':'saved-only full factorial and original native summary counters; NOT BPTT replay',
  'result':audit(sys.argv[1])},sort_keys=True,indent=2))
