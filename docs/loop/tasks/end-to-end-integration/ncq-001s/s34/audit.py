#!/usr/bin/env python3
"""S34 strictly posthoc read-only capture/commit/origin localization.
No training, selection, or change of previously frozen hypotheses.
"""
from pathlib import Path
from collections import Counter,defaultdict
import hashlib,json
ROOT=Path(__file__).resolve().parent
OUTPUTS={
    "dev":"DEV-NATIVE-ONCE.jsonl",
    "posthoc":"POSTHOC-NATIVE-ONCE.jsonl",
    "prospective":"PROSPECTIVE-NATIVE-ONCE.jsonl",
}
def sha(b):return hashlib.sha256(b).hexdigest()
out={"schema":"ncq001s34-capture-localization/1","read_only_posthoc":True,
     "no_model_fit_or_threshold_change":True,"original_S21_TEST_unopened":True}
for split,name in OUTPUTS.items():
    raw=(ROOT/"evidence"/name).read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    rr=[r for r in rows if r["arm"]=="joint_episode"]
    assert len(rr)=={"dev":32,"posthoc":32,"prospective":64}[split]
    metrics=Counter()
    byword=defaultdict(Counter)
    distances=Counter()
    first_bad=Counter()
    for r in rr:
        c=metrics;w=byword[str(r["template"])]
        c["prompts"]+=1;w["prompts"]+=1
        c["source_captures"]+=r["joint_source_captures"]
        c["query_captures"]+=r["joint_query_captures"]
        c["commits"]+=r["joint_source_commits"]
        c["vetoes"]+=r["joint_capture_vetoes"]
        w["source_captures"]+=r["joint_source_captures"]
        w["query_captures"]+=r["joint_query_captures"]
        w["commits"]+=r["joint_source_commits"]
        w["formatted"]+=r["formatted"]
        # Only a source-action capture is eligible to satisfy source truth.
        source_steps=[e[3] for e in r["events"] if e[1] and e[3]>=0]
        query_steps=[e[3] for e in r["events"] if e[2] and e[3]>=0]
        assert len(source_steps)<=r["joint_source_captures"]
        assert len(query_steps)<=r["joint_query_captures"]
        capture_steps=source_steps+query_steps
        correct_ends=set(r["ends"])
        c["correct_source_capture"]+=sum(t in r["ends"][:2] for t in source_steps)
        c["correct_query_capture"]+=sum(t==r["ends"][2] for t in query_steps)
        c["wrong_capture"]+=sum(t not in correct_ends for t in capture_steps)
        w["correct_source_capture"]+=sum(t in r["ends"][:2] for t in source_steps)
        w["correct_query_capture"]+=sum(t==r["ends"][2] for t in query_steps)
        w["wrong_capture"]+=sum(t not in correct_ends for t in capture_steps)
        mem={e[0]:e for e in r["memory"]}
        writer_origin=[mem[r["values"][j]][6]==r["ends"][j] for j in (0,1)]
        query_origin=r["events"][-1][4]==r["ends"][2]
        c["both_writers_correct"]+=all(writer_origin)
        c["any_writer_correct"]+=any(writer_origin)
        c["query_correct"]+=query_origin
        c["all_three_correct"]+=all(writer_origin) and query_origin
        for t in capture_steps:
            nearest=min(r["ends"],key=lambda x:abs(x-t))
            d=t-nearest
            distances[d]+=1
        if capture_steps and all(t not in correct_ends for t in capture_steps):
            first_bad[str(capture_steps[0]-r["ends"][0])]+=1
    out[split]={"sha256":sha(raw),"counts":dict(c),
        "per_wording":{k:dict(v) for k,v in sorted(byword.items())},
        "capture_offset_to_nearest_true_actor_end":{str(k):v for k,v in sorted(distances.items())},
        "first_wrong_capture_offset_from_first_source_actor_end":dict(first_bad)}
print(json.dumps(out,indent=2,sort_keys=True))
