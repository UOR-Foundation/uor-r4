#!/usr/bin/env python3
"""Independent NumPy rederivation of saved actual native AR028n full WQ/WK
true/wrong BPE gradients, 11264D signed AdamW/directional delta and original
actor physical source Q64/K64 score margin. No import from audit.py.
"""
import json,sys,numpy as np,math,hashlib
from pathlib import Path
from itertools import product
def records(path,stage):
 return [json.loads(s) for s in Path(path).read_text().splitlines()
   if json.loads(s)['stage']==stage]
def dot(a,b):
 return int(np.dot(np.asarray(a,dtype=np.int64),np.asarray(b,dtype=np.int64)))
def compact(x):
 return hashlib.sha256(Path(x).read_bytes()).hexdigest()
def inspect(native,source,export,top):
 rows=records(native,'AR028N_ACTUAL_NATIVE_PARAMETER_STEP')
 batches=records(source,'AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD')
 original=records(export,'AR028N_FROZEN_NATIVE_PARAMETER_ARRAYS')
 assert len(rows)==6 and len(batches)==48 and len(original)==1
 weights=original[0]
 t={};w={}
 for wrong in (False,True):
  subset=[r for r in batches if r['arm'].endswith('wrong_BPE')==wrong]
  assert len(subset)==24
  t[wrong]={}
  for k in ('WQ','WK'):
   raw=np.array([r[f'{k}_param_gradient_i64'] for r in subset],dtype=np.int64)
   assert raw.shape==(24,11264)
   t[wrong][k]=np.sum(raw,axis=0,dtype=np.int64)
 true=t[False];other=t[True]
 contrast={k:true[k]-other[k] for k in ('WQ','WK')}
 summary={}
 for k in ('WQ','WK'):
  u=true[k].astype(float);v=other[k].astype(float)
  cos=float(np.dot(u,v)/(np.linalg.norm(u)*np.linalg.norm(v)))
  relative=float(2*np.linalg.norm(u-v)/np.linalg.norm(u+v))
  summary[k]={'native_true_vs_wrong_batch_cosine':cos,
   'contrast_gradient_norm_relative_to_common_mode':relative,
   'contrast_nonzero':int(np.count_nonzero(contrast[k]))}
 out={}
 for r in rows:
  name=r['arm']
  if name=='adam_true_original_BPE':g=true
  elif name=='adam_wrong_original_BPE':g=other
  elif name=='adam_counterfactual_true_minus_wrong':g=contrast
  elif name=='adam_counterfactual_wrong_minus_true':
   g={k:-contrast[k] for k in contrast}
  else:g=contrast
  result={}
  for k in ('WQ','WK'):
   actual=np.asarray(r[f'native_{k}_parameter_delta_i64'],dtype=np.int64)
   assert actual.shape==(11264,)
   assert dot(actual,g[k])==int(r[f'original_{k}_gradient_dot_update'])
   d=actual.astype(float);gv=g[k].astype(float)
   n=float(np.linalg.norm(d)*np.linalg.norm(gv))
   result[k]={'actual_signed_gradient_dot_update':int(r[f'original_{k}_gradient_dot_update']),
      'actual_change_count':int(np.count_nonzero(actual)),
      'actual_gradient_cos_update':float(np.dot(gv,d)/n) if n else None}
   if name.startswith('direct_'):
    base=np.asarray(weights[f'original_{k}_i16'],dtype=np.int64)
    scale=int(np.max(np.abs(contrast[k]))) or 1
    sign=-1 if name.startswith('direct_descent') else 1
    moved=np.asarray([max(-32768,min(32767,int(v)+((abs(sign*int(x)*16)//scale)*(1 if sign*int(x)>=0 else -1))))-int(v)
     for v,x in zip(base,contrast[k])],dtype=np.int64)
    assert np.array_equal(moved,actual),'full exact source-agnostic native direct parameter intervention'
  out[name]=result
 return {'topology':top,'frozen_AR028F_original_sha256':compact(source),
   'AR028n_original_native_SHA256':compact(native),
   'original_parameter_export_SHA256':compact(export),
   'frozen_true_wrong_common_mode':summary,
   'original_native_all_arm_parameter_direction':out}
if __name__=='__main__':
 assert len(sys.argv)==7
 result={name:inspect(sys.argv[1+i],sys.argv[3+i],sys.argv[5+i],name)
   for i,name in enumerate(('ring1','ring7'))}
 print(json.dumps({'status':'PASS','runs':result},sort_keys=True,indent=2))
