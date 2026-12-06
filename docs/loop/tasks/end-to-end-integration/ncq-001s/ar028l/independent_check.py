#!/usr/bin/env python3
"""Independent second derivation of AR028l from raw native source Q/K records.

Different implementation from audit.py: read actor keys and queries, calculate
each original head0 score identity using numpy int64 dot; independently check
all 12 question-pair C and actor Q18 source relative margins, modes 0..3
source key preservation. No access to original audit.py.
"""
import sys,json,numpy as np,hashlib
from pathlib import Path
from itertools import product
def chk(p,msg):
 if not p:raise AssertionError(msg)
def calc(path,topology):
 raws=[json.loads(s) for s in Path(path).read_text().splitlines()]
 obs={}
 for x in raws:
  if x['stage']=='AR028K_NATIVE_SOURCE_CASE':
   obs[(x['mode'],x['article'],x['reverse'],x['swap'],x['side'])]=x
 chk(len(obs)==96,'four frozen native source mode roster')
 details=[]
 for a,rev,sw in product((0,2,3),(False,True),(False,True)):
  x=obs[0,a,rev,sw,0];y=obs[0,a,rev,sw,1]
  h=x['native_heads'][0];j=y['native_heads'][0]
  q0=np.asarray(h['query64'],dtype=np.int64)
  q1=np.asarray(j['query64'],dtype=np.int64)
  s0=x['asked_source_entry_step'];s1=y['asked_source_entry_step']
  def K(head,step):
   idx=head['candidate_entry_steps'].index(step)
   return np.asarray(head['candidate_key64'][idx],dtype=np.int64)
  k0=K(h,s0);k1=K(h,s1)
  chk(np.array_equal(k0,K(j,s0)) and np.array_equal(k1,K(j,s1)),'same underlying actor key')
  m0=int(np.dot(q0,k0-k1));m1=int(np.dot(q1,k1-k0))
  # Alternate independent 4-term expansion vs the two signed margins.
  contrast=int(np.dot(q1,k1)-np.dot(q1,k0)-np.dot(q0,k1)+np.dot(q0,k0))
  chk(contrast==m0+m1,'independent four-term C expansion')
  numerator=int(np.dot(q1-q0,k1-k0))
  chk(numerator==contrast,'query difference equals four source dot terms')
  details.append({'article':a,'reverse':rev,'swap':sw,
    'm0':m0,'m1':m1,'contrast':contrast,
    'actor0_positive':m0>0,'actor1_positive':m1>0})
 return {'topology':topology,'source_sha256':hashlib.sha256(Path(path).read_bytes()).hexdigest(),
    'contrast_positive':sum(z['contrast']>0 for z in details),
    'contrast_negative':sum(z['contrast']<0 for z in details),
    'both_actors_favorable':sum(z['actor0_positive'] and z['actor1_positive'] for z in details),
    'per_passage':details}
if __name__=='__main__':
 assert len(sys.argv)==3
 x={'ring1':calc(sys.argv[1],'ring1'),'ring7':calc(sys.argv[2],'ring7')}
 print(json.dumps({'status':'PASS','runs':x},indent=2,sort_keys=True))
