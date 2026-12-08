#!/usr/bin/env python3
"""Independent saved-only original native Q64/K64 vector and actor-pair audit.
Actual original native kernel exact integer round-shift is reproduced from
saved Q/K coordinates, but R4 original forward inference is NOT replayed.
"""
import hashlib,json,statistics,math,sys,collections
from pathlib import Path
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKEN='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def require(x,m):
 if not x:raise AssertionError(m)
def dot(a,b):return sum(int(x)*int(y) for x,y in zip(a,b))
def norm(a):return math.sqrt(dot(a,a))
def native_score(a,b):
 raw=dot(a,b)
 value=(raw+(1<<17))>>18
 return max(-(1<<31),min((1<<31)-1,value))
def cosine(a,b):
 na,nb=norm(a),norm(b)
 return dot(a,b)/(na*nb) if na and nb else None
def run(p,topology):
 raw=Path(p).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 counts=collections.Counter(x['stage'] for x in rows)
 require(counts=={'seal':1,'identity_parity':1,'AR027L_ORIGINAL_NATIVE_VECTOR':24,'AR027L_VECTOR_COMPLETE':1},'stage census')
 seal=rows[0]
 require(seal['original_checkpoint_sha256']==MODEL and seal['original_tokenizer_sha256']==TOKEN and seal['cross_plane_variant']==topology,'frozen model/tokenizer and topology')
 require(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5],'original train split')
 require(seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],'no sealed data or promotion')
 require(rows[-1]['frozen_original_checkpoint_unchanged'] and rows[-1]['S21_TEST_unopened'] and rows[-1]['no_model_promotion'],'final seal')
 cases=[x for x in rows if x['stage']=='AR027L_ORIGINAL_NATIVE_VECTOR']
 grouped=collections.defaultdict(dict)
 for x in cases:
  require(x['source_positions_posthoc_grading_only'] and x['reference_prepared_native_forward'] and x['frozen_original_native_inputs'],'no source oracle')
  require(x['query_token_count']>0,'nonempty query')
  a=x['query64'];b=x['actor0_key64'];c=x['actor1_key64'];pr=x['protocol_key64']
  require(all(len(v)==64 for v in (a,b,c,pr)),'64D native Q and physical K')
  require(x['actor_source_writer_steps']==[v-1 for v in x['actor_source_value_steps']],'source causal writer lag')
  require(x['protocol_key_writer_step']==3,'protocol prefix writer location')
  require(native_score(a,b)==x['native_original_actor0_score'],'native integer QK0 parity')
  require(native_score(a,c)==x['native_original_actor1_score'],'native integer QK1 parity')
  require(native_score(a,pr)==x['native_original_protocol_score'],'native integer protocol key parity')
  require(x['native_original_actor0_minus_actor1']==native_score(a,b)-native_score(a,c),'original signed actor margin parity')
  key=(x['article'],x['reverse'],x['swap'])
  require(x['side'] not in grouped[key],'unique paired side')
  grouped[key][x['side']]=x
 require(len(grouped)==12 and all(set(v)=={0,1} for v in grouped.values()),'twelve paired actor questions')
 pairs=[]
 for key,cases in sorted(grouped.items()):
  a,b=cases[0],cases[1]
  q0,q1=a['query64'],b['query64']
  k0,k1=a['actor0_key64'],a['actor1_key64']
  require(a['actor_source_value_steps']==b['actor_source_value_steps'],'same causal passage source value positions')
  require(a['actor0_key64']==b['actor0_key64'] and a['actor1_key64']==b['actor1_key64'],
          'physical source keys EXACT same across actor questions')
  require(a['protocol_key64']==b['protocol_key64'],'physical protocol key EXACT same across actor questions')
  qdelta=[x-y for x,y in zip(q0,q1)]
  kdelta=[x-y for x,y in zip(k0,k1)]
  m0=a['native_original_actor0_minus_actor1']
  m1=b['native_original_actor0_minus_actor1']
  raw0=dot(q0,kdelta);raw1=dot(q1,kdelta)
  delta_dot=dot(qdelta,kdelta)
  require(raw0-raw1==delta_dot,'bilinear original integer numerator identity')
  require(m0==native_score(q0,k0)-native_score(q0,k1),'side 0 independently scored')
  require(m1==native_score(q1,k0)-native_score(q1,k1),'side 1 independently scored')
  common2=m0+m1
  differential2=m0-m1
  reciprocal=(m0>0 and m1<0)
  require(reciprocal==(differential2>abs(common2) and differential2>0),
          'signed exact reciprocal physical margin condition')
  pairs.append({
   'article':key[0],'reverse':key[1],'swap':key[2],
   'q0_token_count':a['query_token_count'],'q1_token_count':b['query_token_count'],
   'query_norm0':norm(q0),'query_norm1':norm(q1),
   'query_difference_norm':norm(qdelta),'query_cosine':cosine(q0,q1),
   'actor_key_norm0':norm(k0),'actor_key_norm1':norm(k1),
   'actor_key_difference_norm':norm(kdelta),'actor_key_cosine':cosine(k0,k1),
   'query_delta_and_actor_key_delta_cosine':cosine(qdelta,kdelta),
   'raw_actor0_margin_q0':raw0,'raw_actor0_margin_q1':raw1,
   'raw_query_discrimination_numerator':delta_dot,
   'physical_actor0_margin_q0':m0,'physical_actor0_margin_q1':m1,
   'common_margin_x2':common2,'actor_contrast_x2':differential2,
   'reciprocal_source_selection':reciprocal,
   'correct_direction_actor_discrimination':differential2>0,
   'source_writer_key_exact_identity_across_queries':True,
   'protocol_writer_key_exact_identity_across_queries':True,
   'protocol_score_q0':a['native_original_protocol_score'],
   'protocol_score_q1':b['native_original_protocol_score'],
   'actor_source_value_steps':a['actor_source_value_steps']
  })
 def median_defined(field):
  vals=[x[field] for x in pairs if x[field] is not None]
  return statistics.median(vals) if vals else None
 return {
  'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),
  'records':len(rows),'train_cases':len(grouped)*2,'paired_actor_questions':len(pairs),
  'reciprocal_source_pairs':sum(x['reciprocal_source_selection'] for x in pairs),
  'correct_actor_discrimination_direction':sum(x['correct_direction_actor_discrimination'] for x in pairs),
  'median_query_cosine':median_defined('query_cosine'),
  'median_query_difference_norm':median_defined('query_difference_norm'),
  'median_actor_key_cosine':median_defined('actor_key_cosine'),
  'median_actor_key_difference_norm':median_defined('actor_key_difference_norm'),
  'median_query_delta_actor_key_delta_cosine':median_defined('query_delta_and_actor_key_delta_cosine'),
  'median_absolute_common_margin':statistics.median(abs(x['common_margin_x2'])/2 for x in pairs),
  'median_absolute_actor_discrimination':statistics.median(abs(x['actor_contrast_x2'])/2 for x in pairs),
  'writer_key_equal_for_all_pairs':all(x['source_writer_key_exact_identity_across_queries'] for x in pairs),
  'protocol_writer_key_equal_for_all_pairs':all(x['protocol_writer_key_exact_identity_across_queries'] for x in pairs),
  'paired_details':pairs}
if __name__=='__main__':
 require(len(sys.argv)==3,'usage: audit.py original-ring1.jsonl original-ring7.jsonl')
 runs=[run(sys.argv[1],'ring1'),run(sys.argv[2],'ring7')]
 require(all(x['records']==27 and x['paired_actor_questions']==12 and x['reciprocal_source_pairs']==0 for x in runs),
         'original negative source binding')
 print(json.dumps({'schema':'ar027l/original-native-Q64-K64-actor-contrast/1',
   'status':'PASS','audit_scope':'independent exact integer native QK score replay and full-vector paired causal geometric decomposition; native model inference not reexecuted in auditor',
   'runs':runs},sort_keys=True,indent=2))
