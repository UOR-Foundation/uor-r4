import json,sys,statistics,math,collections,hashlib
from pathlib import Path
raw=Path(sys.argv[1]).read_bytes()
rows=list(map(json.loads,raw.splitlines()))
assert len(rows)==496
out={"sha256":hashlib.sha256(raw).hexdigest(),"arms":{},"gradient_cosines":[]}
for arm in sorted({r["arm"] for r in rows if r["stage"]=="strict_pair"}):
 a=[r for r in rows if r["stage"]=="strict_pair" and r["arm"]==arm]
 assert len(a)==12
 c=[(r["actor0_query_margin"]+r["actor1_query_margin"])/2 for r in a]
 d=[(r["actor0_query_margin"]-r["actor1_query_margin"])/2 for r in a]
 out["arms"][arm]={"median_abs_common":statistics.median(map(abs,c)),"median_abs_differential":statistics.median(map(abs,d)),"minimum_ratio_nonzero_d":min(abs(x/y) for x,y in zip(c,d) if y),"correct_direction":sum(y>0 for y in d),"reciprocal":sum(y>abs(x) for x,y in zip(c,d)),"sign_patterns":dict(collections.Counter(("+" if x+y>0 else "-" if x+y<0 else "0")+("+" if x-y>0 else "-" if x-y<0 else "0") for x,y in zip(c,d)))}
for arm in sorted({r["arm"] for r in rows if r["stage"]=="train_original_BPE_gradient"}):
 for e in (0,1):
  pairs=collections.defaultdict(dict)
  for r in rows:
   if r["stage"]=="train_original_BPE_gradient" and r["arm"]==arm and r["epoch"]==e:pairs[(r["article"],r["reverse"],r["swap"])][r["side"]]=r
  assert len(pairs)==12
  cos=[]
  for v in pairs.values():
   x,y=[v[i]["theta_grad_32"]+sum(v[i]["conditioner_grad_32x2"],[]) for i in (0,1)]
   n=math.sqrt(sum(t*t for t in x)*sum(t*t for t in y))
   if n:cos.append(sum(t*u for t,u in zip(x,y))/n)
  out["gradient_cosines"].append({"arm":arm,"epoch":e,"nonzero_pairs":len(cos),"mean_cosine":statistics.mean(cos) if cos else None})
print(json.dumps(out,indent=2,sort_keys=True))
