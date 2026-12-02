#!/usr/bin/env python3
"""Verify sealed S17 code/roster, single-open test, and source-pair geometry."""
import json,hashlib,math,statistics,pathlib,re
p=pathlib.Path(__file__).resolve().parent
e=p/'evidence'
sha=lambda b:hashlib.sha256(b).hexdigest()
sealbytes=(e/'S17-PREFLIGHT.json').read_bytes();seal=json.loads(sealbytes)
digest=sha(sealbytes)
assert digest=='e83e6bdc08ca8e01e45022049d4cdc1526fad2c288926de172133617496ea827'
assert (e/'TEST-OPENED.lock').read_text()==digest
assert seal['code_sha']==sha((p/'src/main.rs').read_bytes())
assert seal['schema']=='ncq001s17/1'
assert (seal['train_articles'],seal['dev_articles'],seal['test_articles'])==(18,6,6)
cases=[json.loads(l) for file in ['preflight.jsonl','test.jsonl'] for l in (e/file).read_text().splitlines()]
assert len(cases)==30 and [r['article'] for r in cases]==list(range(30))
assert [r['split'] for r in cases]==['train']*18+['dev']*6+['test']*6
def roster(path,kind):
 s=path.read_text();m=re.search(r'const\s+'+kind+r'\s*:\s*\[&str;\s*60\s*\]\s*=\s*\[(.*?)\];',s,re.S)
 assert m,(path,kind)
 a=re.findall(r'"([^"]+)"',m.group(1))
 assert len(a)==len(set(a))==60
 return a
actors=roster(p/'src/main.rs','ACTORS')
values=roster(p/'src/main.rs','ITEMS')
lines=[]
for i in range(30):
 f=lambda j:f"{actors[2*i+j]} carried the {values[2*i+j]}."
 passage=f(0)+' '+f(1) if i%2==0 else f(1)+' '+f(0)
 for side in [0,1]:
  split='train' if i<18 else 'dev' if i<24 else 'test'
  full=f"{passage} What did {actors[2*i+side]} carry?"
  lines.append(f"{split}|{i}|{side}|{actors[2*i+side]}|{values[2*i+side]}|{full}")
assert sha('\n'.join(lines).encode())==seal['roster_sha']
root=p.parent
a13=roster(root/'s13/src/main.rs','PERSONS');v13=roster(root/'s13/src/main.rs','VALUES')
a14=roster(root/'s14/src/main.rs','ACTORS');v14=roster(root/'s14/src/main.rs','ITEMS')
overlapA=sorted(set(actors)&set(a13));overlapV=sorted(set(values)&set(v13))
assert overlapA==['Nolan','Yara'] and overlapV==['chalk','marble']
assert not set(actors)&set(a14) and not set(values)&set(v14)
names=['passage_end','question_open','before_actor','actor_end','question_mark','assistant_end']
for case in cases:
 s=case['stages']
 assert len(s)==6 and [x['stage'] for x in s]==names
 assert all(x['paired_dot_sign']==((int(x['paired_dot'])>0)-(int(x['paired_dot'])<0)) for x in s)
 assert all(x['question_swapped_sign']==-x['paired_dot_sign'] and x['question_blind_sign']==0 for x in s)
 assert all(x['both_reciprocal']==(x['A_margin_gold_minus_other']>0 and x['B_margin_gold_minus_other']>0) for x in s)
 assert all(x['both_gold_top8']==(x['A_gold_rank']<=8 and x['B_gold_rank']<=8) for x in s)
 assert all(math.isfinite(x['paired_cosine']) for x in s)
 # Archived instrument passes its own matched key as the alleged unrelated key.
 # Retain the field for provenance but prohibit treating it as a negative control.
 assert all(x['unrelated_key_dot']==x['paired_dot'] for x in s)
 assert all(x['query_difference_l1']==0 and x['paired_dot_sign']==0 and not x['both_reciprocal'] for x in s[:3])
for cohort in ['train','dev','test','all']:
 rows=cases if cohort=='all' else [x for x in cases if x['split']==cohort]
 assert len(rows)=={'train':18,'dev':6,'test':6,'all':30}[cohort]
 for i,name in enumerate(names):
  a=[r['stages'][i] for r in rows]
  print(json.dumps({'cohort':cohort,'stage':name,'articles':len(a),
   'positive':sum(x['paired_dot_sign']>0 for x in a),'negative':sum(x['paired_dot_sign']<0 for x in a),
   'zero':sum(x['paired_dot_sign']==0 for x in a),'reciprocal':sum(x['both_reciprocal'] for x in a),
   'both_top8':sum(x['both_gold_top8'] for x in a),'median_cosine':statistics.median(x['paired_cosine'] for x in a)},sort_keys=True))
print(json.dumps({'seal_sha256':digest,'code_sha256':seal['code_sha'],'roster_sha256':seal['roster_sha'],
 'one_time_TEST_lock':True,'S13_actor_word_overlap':overlapA,'S13_value_word_overlap':overlapV,
 'S14_actor_word_overlap':[],'S14_value_word_overlap':[]},sort_keys=True))
