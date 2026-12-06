#!/usr/bin/env python3
"""AR027u original immutable U1024 vs input E/output fine R and coarse C.

Saved-native evidence only, independently recompute all 36x4 dots and six token
ranks. Original untied hierarchical output uses separate projections; these
raw dots are NOT native head logits and do not equal next-BPE correctness.
"""
import json,hashlib,math,sys,statistics
from pathlib import Path
from collections import Counter
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(c,m):
 if not c:raise AssertionError(m)
def dot(a,b):return sum(int(x)*int(y) for x,y in zip(a,b))
def cos(a,b):
 a2=dot(a,a);b2=dot(b,b)
 return dot(a,b)/math.sqrt(a2*b2) if a2>0 and b2>0 else None
def audit(path,topo):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 need(Counter(r['stage'] for r in rows)=={
  'seal':1,'identity_parity':1,
  'AR027U_FROZEN_NATIVE_EMBEDDING_ROW':6,
  'AR027U_FROZEN_DUALITY_PAIR':36,'AR027U_DUALITY_COMPLETE':1},
  '45 original native records')
 seal=rows[0];end=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and seal['original_tokenizer_sha256']==TOK
    and seal['cross_plane_variant']==topo and
    seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
    and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
    'frozen model/tokenizer and original strict split')
 need(end['frozen_checkpoint_sha256']==MODEL and end['S21_TEST_unopened']
    and end['no_model_promotion'] and end['source_addresses_grading_only'],
    'frozen original model exit')
 native=[r for r in rows if r['stage']=='AR027U_FROZEN_NATIVE_EMBEDDING_ROW']
 bytoken={x['original_token']:x for x in native}
 need(len(bytoken)==6 and len({r['value_word'] for r in native})==6,
    'six unique TRAIN value BPE tokens')
 expected_words=['arrow','balloon','beach','bicycle','bookshelf','branch']
 need([r['value_word'] for r in native]==expected_words,
    'exact original TRAIN lexical values; strict articles excluded')
 dim=1024
 for x in native:
  slot=x['true_vocab_slot']
  need(x['coarse_cell']==slot//64 and x['fine_slot']==slot%64,
    'true original hierarchical vocabulary slot')
  for name in ('original_physical_value_U','original_input_embedding_E',
     'original_untied_fine_readout_R','original_output_coarse_centroid_C'):
   need(len(x[name])==dim,'original 1024D vector dimension '+name)
  need(len(x['original_physical_key_K64'])==64,
    'original 64D causal source key distinct from readout space')
  need(x['source_writer_step']==x['source_value_step']-1
    and x['source_value_step']>=4 and
    x['input_and_output_untied'] and x['source_grading_only']
    and x['native_inference_unchanged'],'original physical causal lag and no teacher')
  need(all(-(1<<31)<=v<(1<<31) for v in x['original_physical_value_U']),
    'native physical U uses signed i32')
  for name in ('original_input_embedding_E','original_untied_fine_readout_R',
               'original_output_coarse_centroid_C'):
   need(all(-(1<<15)<=v<(1<<15) for v in x[name]),
       'original native learned i16 row weights')
 pairs=[x for x in rows if x['stage']=='AR027U_FROZEN_DUALITY_PAIR']
 need({(x['row'],x['output_candidate']) for x in pairs}==
    {(i,j) for i in range(6) for j in range(6)},'full 6 by 6 candidate matrix')
 matrix={name:[[None]*6 for _ in range(6)] for name in
    ('E','R','C','R_plus_C')}
 cosmatrix={name:[[None]*6 for _ in range(6)] for name in matrix}
 for x in pairs:
  i=x['row'];j=x['output_candidate']
  need(x['input_value_word']==native[i]['value_word']
    and x['output_candidate_word']==native[j]['value_word']
    and x['same_original_BPE_token']==(i==j)
    and x['native_inference_not_using_this_dot'],
    'original six-value identity and exploratory-only dot')
  U=native[i]['original_physical_value_U'];output=native[j]
  E=output['original_input_embedding_E'];R=output['original_untied_fine_readout_R']
  C=output['original_output_coarse_centroid_C']
  vectors={'E':E,'R':R,'C':C,
    'R_plus_C':[int(a)+int(b) for a,b in zip(R,C)]}
  recorded={'E':'dot_U_input_E','R':'dot_U_fine_R',
    'C':'dot_U_coarse_C','R_plus_C':'dot_U_exploratory_R_plus_C'}
  for name,v in vectors.items():
   result=dot(U,v)
   need(result==int(x[recorded[name]]),
     f'full 1024D recomputed exact integer cross dot {name}')
   matrix[name][i][j]=result
   cosmatrix[name][i][j]=cos(U,v)
 ranking={}
 for name,m in matrix.items():
  # Same-token rank among other five candidate output representations, DESC.
  ranks=[1+sum(m[i][j]>m[i][i] for j in range(6) if j!=i)
    for i in range(6)]
  cr=cosmatrix[name]
  cosine_ranks=[1+sum((cr[i][j] if cr[i][j] is not None else -2)>
                      (cr[i][i] if cr[i][i] is not None else -2)
                      for j in range(6) if j!=i) for i in range(6)]
  ranking[name]={
   'native_raw_dot_same_token_ranks':ranks,
   'native_raw_dot_same_token_top1':sum(v==1 for v in ranks),
   'cosine_same_token_ranks':cosine_ranks,
   'cosine_same_token_top1':sum(v==1 for v in cosine_ranks),
   'mean_native_raw_dot_rank':statistics.mean(ranks),
   'median_same_token_cosine':statistics.median(cr[i][i] for i in range(6))
  }
 return {'topology':topo,'raw_sha256':hashlib.sha256(raw).hexdigest(),
    'records':len(rows),'original_train_value_tokens':[
       {'word':x['value_word'],'token':x['original_token'],
        'original_vocab_slot':x['true_vocab_slot'],
        'coarse_cell':x['coarse_cell'],'fine_slot':x['fine_slot'],
        'source_step':x['source_value_step']}
       for x in native],
    'rankings':ranking,
    'raw_dot_cross_matrices':matrix,
    'cosine_cross_matrices':cosmatrix,
    'native_hierarchical_output_head_not_equivalent_to_raw_U_dot_output':True}
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py ring1-original.jsonl ring7-original.jsonl')
 result={topo:audit(path,topo) for topo,path in
         zip(('ring1','ring7'),sys.argv[1:])}
 for name in ('E','R','C','R_plus_C'):
  need(result['ring1']['rankings'][name]==result['ring7']['rankings'][name],
    'original native lexical-space ranks across ring geometries')
 print(json.dumps({'schema':'ar027u/original-native-input-output-token-duality/1',
  'status':'PASS',
  'scope':'independent original native full 1024D U/E/R/C integer dot and descriptive cosine; no forward/BPTT replay and not actual output head logits',
  'runs':result},sort_keys=True,indent=2))
