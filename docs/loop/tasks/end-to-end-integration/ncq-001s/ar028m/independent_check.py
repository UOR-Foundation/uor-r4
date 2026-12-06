#!/usr/bin/env python3
"""Independent NumPy int64 true/wrong Q64 original BPE gradient check.

Uses raw genuine AR028d BPTT and original AR028k physical actor keys; computes
the exact signed four-dot expansion for paired gradient contrast without
loading or importing audit.py. Source identity only posthoc verification.
"""
import json,sys,numpy as np,hashlib
from pathlib import Path
from itertools import product
def load(path,stage):
 a=[json.loads(x) for x in Path(path).read_text().splitlines()]
 return [x for x in a if x['stage']==stage]
def dot(a,b):
 return int(np.dot(np.asarray(a,dtype=np.int64),np.asarray(b,dtype=np.int64)))
def run(dp,kp,t):
 d=load(dp,'AR028D_SHIFT8_NATIVE_QUERY_CREDIT')
 k=load(kp,'AR028K_NATIVE_SOURCE_CASE')
 dd={(x['article'],x['reverse'],x['swap'],x['side'],x['wrong_target_control']):x for x in d}
 kk={(x['article'],x['reverse'],x['swap'],x['side']):x for x in k if x['mode']==0}
 assert len(dd)==48 and len(kk)==24
 out=[]
 for a,rev,sw in product((0,2,3),(False,True),(False,True)):
  T0,T1=[dd[(a,rev,sw,i,False)] for i in (0,1)]
  W0,W1=[dd[(a,rev,sw,i,True)] for i in (0,1)]
  K0=np.asarray(T0['actor0_key64'],dtype=np.int64)
  K1=np.asarray(T0['actor1_key64'],dtype=np.int64)
  D=K1-K0
  Q0=np.asarray(T0['original_query64'],dtype=np.int64)
  Q1=np.asarray(T1['original_query64'],dtype=np.int64)
  G0=np.asarray(T0['native_original_dq_raw64'],dtype=np.int64)
  G1=np.asarray(T1['native_original_dq_raw64'],dtype=np.int64)
  H0=np.asarray(W0['native_original_dq_raw64'],dtype=np.int64)
  H1=np.asarray(W1['native_original_dq_raw64'],dtype=np.int64)
  assert np.array_equal(K0,np.asarray(T1['actor0_key64'],dtype=np.int64))
  assert np.array_equal(K1,np.asarray(T1['actor1_key64'],dtype=np.int64))
  trueC=int(np.dot(-G1,D)+np.dot(G0,D))
  wrongC=int(np.dot(-H1,D)+np.dot(H0,D))
  # Four-term alternate independent expansion through two physical source keys.
  t4=int(-np.dot(G1,K1)+np.dot(G1,K0)+np.dot(G0,K1)-np.dot(G0,K0))
  w4=int(-np.dot(H1,K1)+np.dot(H1,K0)+np.dot(H0,K1)-np.dot(H0,K0))
  assert trueC==t4 and wrongC==w4
  out.append({
   'article':a,'reverse':rev,'swap':sw,
   'native_original_query_pair_contrast':int(np.dot(Q1-Q0,D)),
   'true_gradient_reciprocal_source_downhill_dot':trueC,
   'wrong_gradient_reciprocal_source_downhill_dot':wrongC,
   'true_actor0_downhill':int(np.dot(G0,D)),
   'true_actor1_downhill':int(-np.dot(G1,D)),
   'wrong_actor0_downhill':int(np.dot(H0,D)),
   'wrong_actor1_downhill':int(-np.dot(H1,D)),
   'source_receipt_SHA256':hashlib.sha256(Path(dp).read_bytes()).hexdigest()
  })
 return {'topology':t,'cases':out,'true_positive':sum(x['true_gradient_reciprocal_source_downhill_dot']>0 for x in out),
 'wrong_positive':sum(x['wrong_gradient_reciprocal_source_downhill_dot']>0 for x in out)}
if __name__=='__main__':
 assert len(sys.argv)==5
 a=run(sys.argv[1],sys.argv[3],'ring1');b=run(sys.argv[2],sys.argv[4],'ring7')
 print(json.dumps({'status':'PASS','runs':{'ring1':a,'ring7':b}},sort_keys=True,indent=2))
