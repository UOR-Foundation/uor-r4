#!/usr/bin/env python3
"""Post-result exploratory frozen-weight feature-ablation diagnostic.
Never used for model/parameter selection or predeclared qualification.
"""
import sys,importlib.util,json,collections
from pathlib import Path
spec=importlib.util.spec_from_file_location("independent_ar020",str(Path(__file__).with_name("audit.py")))
m=importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
source=Path(sys.argv[1])
tok=Path(sys.argv[2])
out=Path(sys.argv[3])
word_starts={v for k,v in json.loads(tok.read_bytes())["model"]["vocab"].items() if k.startswith("Ġ")}
r=[json.loads(x) for x in source.read_text().splitlines() if x]
rows=[x for x in r if x["stage"]=="row"]
normal_data=[(x,m.all_candidates(x["tokens"],word_starts)) for x in rows]
w,trainhistory=m.train(normal_data,False)
orig_add=m.add
def chosen_with(filtername,row):
    def add(f,s):
        if filtername=="all":pass
        elif filtername=="no_query_overlap" and (s.startswith("overlap") or s.startswith("match_")):return
        elif filtername=="no_local_vocabulary" and s.startswith("local:"):return
        elif filtername=="position_only" and (s.startswith("overlap") or s.startswith("match_") or s.startswith("local:")):return
        elif filtername=="no_position" and (s.startswith("sent_rank") or s.startswith("to_end") or s.startswith("from_start") or s.startswith("source_bucket") or s.startswith("sentence_length") or s in ("last_word_before_period","first_word_in_sentence")):return
        orig_add(f,s)
    m.add=add
    try:cs=m.all_candidates(row["tokens"],word_starts)
    finally:m.add=orig_add
    i=m.choose(w,cs)
    return cs[i][1] if i is not None else row["native_greedy"]
stats=[]
for mode in ["all","no_query_overlap","no_local_vocabulary","position_only","no_position"]:
    choices={}
    for row in rows:
        if row["article"]<2:continue
        key=(row["panel"],row["article"],row["reverse"],row["swap"],row["side"])
        choices[key]=chosen_with(mode,row)
    for panel in m.PANELS:
        rs=[x for x in rows if x["article"]>=2 and x["panel"]==panel]
        hits=0;groups=collections.defaultdict(dict)
        for x in rs:
            key=(x["panel"],x["article"],x["reverse"],x["swap"],x["side"])
            good=choices[key]==x["target"]
            hits+=good
            groups[(x["article"],x["reverse"],x["swap"])][x["side"]]=good
        reciprocal=sum(z.get(0,False) and z.get(1,False) for z in groups.values())
        stats.append(dict(mode=mode,panel=panel,correct=hits,n=len(rs),reciprocal=reciprocal))
result=dict(
    schema="ar020/posthoc-feature-ablation/1",
    explicitly_exploratory_after_primary_results=True,
    no_retraining_or_hyperparameter_selection=True,
    original_weight_sha256=m.weights_hash(w),
    heldout_rows=96,features_dropped_at_inference_only=True,
    results=stats,
)
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
for mode in ["all","no_query_overlap","no_local_vocabulary","position_only","no_position"]:
    x=[r for r in stats if r["mode"]==mode]
    print(mode,"hits",sum(r["correct"] for r in x),"reciprocal",sum(r["reciprocal"] for r in x),[(r["panel"],r["correct"]) for r in x])
