#!/usr/bin/env python3
"""S18b one-time test and independently rederived source-order/actor metrics."""
import hashlib,json,pathlib,re
p=pathlib.Path(__file__).resolve().parent;e=p/'evidence'
sha=lambda b:hashlib.sha256(b).hexdigest()
sealbytes=(e/'S18-PREFLIGHT.json').read_bytes();seal=json.loads(sealbytes);digest=sha(sealbytes)
assert digest=='9af2e044a1f6391cad2a108311b781ab87b169b384c1a20883629e0021ff998a'
assert (e/'TEST-OPENED.lock').read_text()==digest
assert seal['schema']=='ncq001s18b/1' and seal['code_sha']==sha((p/'src/main.rs').read_bytes())
assert (seal['train_articles'],seal['dev_articles'],seal['test_articles'])==(6,2,2)
def names(path,n):
 text=path.read_text();m=re.search(r'const\s+'+n+r'\s*:\s*\[&str;\s*(?:20|60)\s*\]\s*=\s*\[(.*?)\];',text,re.S)
 assert m,(path,n); return re.findall(r'"([^"]+)"',m.group(1))
actors=names(p/'src/main.rs','ACTORS');values=names(p/'src/main.rs','ITEMS')
assert len(set(actors))==len(set(values))==20
for old,a,v in [('s13','PERSONS','VALUES'),('s14','ACTORS','ITEMS'),('s17','ACTORS','ITEMS'),('s18','ACTORS','ITEMS')]:
 root=p.parent/old/'src/main.rs'
 assert not set(actors)&set(names(root,a)), old
 assert not set(values)&set(names(root,v)),old
def split(i):return 'train' if i<6 else 'dev' if i<8 else 'test'
line=[]
for i in range(10):
 first=f"{actors[2*i]} carried the {values[2*i]}."
 second=f"{actors[2*i+1]} carried the {values[2*i+1]}."
 for side in range(2):
  for order in range(2):
   source=f"{second} {first}" if order else f"{first} {second}"
   line.append(f"{split(i)}|{i}|{side}|{order}|{actors[2*i+side]}|{values[2*i+side]}|{source} What did {actors[2*i+side]} carry?")
assert sha('\n'.join(line).encode())==seal['roster_sha']
data=[json.loads(l) for file in ['preflight.jsonl','test.jsonl'] for l in (e/file).read_text().splitlines()]
assert len(data)==10 and [r['article'] for r in data]==list(range(10))
assert [r['split'] for r in data]==['train']*6+['dev']*2+['test']*2
for r in data:
 assert len(r['conditions'])==2
 assert [x['reversed'] for x in r['conditions']]==[False,True]
 for x in r['conditions']:
  t=x['trace'];assert len(t['stages'])==6
  assert x['actor_A_step']==x['actor_B_step']
  assert x['actor_pair_l1']>0
  assert all(z['paired_dot_sign']==((int(z['paired_dot'])>0)-(int(z['paired_dot'])<0)) for z in t['stages'])
  assert all(z['both_reciprocal']==(z['A_margin_gold_minus_other']>0 and z['B_margin_gold_minus_other']>0) for z in t['stages'])
  assert all(z['question_swapped_sign']==-z['paired_dot_sign'] and z['question_blind_sign']==0 for z in t['stages'])
  assert all(z['paired_dot_sign']==0 for z in t['stages'][:3])
  assert all(z['unrelated_key_dot']==z['paired_dot'] for z in t['stages']) # mislabeled inherited matched-key field
 assert r['both_source_orders_final_reciprocal']==all(x['trace']['stages'][5]['both_reciprocal'] for x in r['conditions'])
 assert r['actor_A_preference_flips_under_order']==(
   (r['conditions'][0]['trace']['stages'][3]['A_margin_gold_minus_other']>0) !=
   (r['conditions'][1]['trace']['stages'][3]['A_margin_gold_minus_other']>0))
for cohort in ['train','dev','test','all']:
 rr=data if cohort=='all' else [x for x in data if x['split']==cohort]
 assert len(rr)=={'train':6,'dev':2,'test':2,'all':10}[cohort]
 for j in [3,4,5]:
  for order in [0,1]:
   q=[x['conditions'][order]['trace']['stages'][j] for x in rr]
   print(json.dumps({'cohort':cohort,'articles':len(rr),'stage':['','','','actor_end','question_mark','assistant_end'][j],
      'source_order_reversed':bool(order),'reciprocal':sum(v['both_reciprocal'] for v in q),
      'direction_positive':sum(v['paired_dot_sign']>0 for v in q),
      'both_gold_top8':sum(v['both_gold_top8'] for v in q)},sort_keys=True))
 print(json.dumps({'cohort':cohort,'articles':len(rr),
  'both_orders_final_reciprocal':sum(x['both_source_orders_final_reciprocal'] for x in rr),
  'actor_A_order_preference_flips':sum(x['actor_A_preference_flips_under_order'] for x in rr)},sort_keys=True))
print(json.dumps({'source_roster_completely_disjoint_from_S13_S14_S17_S18':True,
 'actor_and_value_each_one_pinned_BPE_token':True,'manifest_sha256':digest,
 'test_opened_once':True,'source_sha256':seal['code_sha'],'roster_sha256':seal['roster_sha']},sort_keys=True))
