#!/usr/bin/env python3
import json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen_b1

errs = []
def bad(m):
    errs.append(m)

FIELDS = ["id", "kind", "pair", "twin", "family", "order", "passage", "question", "facts", "asked", "answer"]
EXC_N = {n.lower() for n in gen_b1.EXCLUDED_NAMES}
EXC_O = set(gen_b1.EXCLUDED_OBJS)
allnames, allobjs = set(), set()
seen_ids, seen_pass = set(), {}

def sents(p):
    return re.split(r"(?<=\.)\s+", p.strip())

for b in range(1, 5):
    path = os.path.join(HERE, f"b1-block{b}.jsonl")
    rows = [json.loads(l) for l in open(path)]
    real = [r for r in rows if r["kind"] == "real"]
    nos = [r for r in rows if r["kind"] == "nosrc"]
    if len(rows) != 600 or len(real) != 450 or len(nos) != 150:
        bad(f"b{b}: counts {len(rows)} {len(real)} {len(nos)}")
    bnames, bobjs, frames, qframes = set(), set(), set(), set()
    sizes, positions = {}, set()
    byid = {r["id"]: r for r in rows}
    for r in rows:
        i = r["id"]
        if list(r.keys()) != FIELDS: bad(f"{i}: fields")
        if i in seen_ids: bad(f"{i}: dup id")
        seen_ids.add(i)
        if r["family"] != "B1": bad(f"{i}: family")
        p, q = r["passage"], r["question"]
        if "?" in p: bad(f"{i}: ? in passage")
        if q.count("?") != 1: bad(f"{i}: question marks")
        if "carried the" in p.lower() or re.search(r"what did .* carry\?", q, re.I): bad(f"{i}: banned frame")
        low = p.lower()
        if q.lower().count(r["asked"].lower()) != 1: bad(f"{i}: asked name in question")
        qframes.add(q.replace(r["asked"], "{n}"))
        if r["asked"].lower() in EXC_N: bad(f"{i}: excluded asked")
        pk = (p, r["asked"])
        if r["kind"] == "real":
            if not re.fullmatch(rf"b1-{b}-\d+-[01]", i): bad(f"{i}: id fmt")
            f = r["facts"]
            k = len(f)
            if not 2 <= k <= 5: bad(f"{i}: size")
            names = [x["name"] for x in f]; objs = [x["value"] for x in f]
            if set(x.keys()) != {"name", "value"} if False else any(set(x) != {"name", "value"} for x in f): bad(f"{i}: fact keys")
            if len(set(names)) != k or len(set(objs)) != k: bad(f"{i}: dup in passage")
            ss = sents(p)
            if not k <= len(ss) <= k + 2: bad(f"{i}: filler count")
            for n, o in zip(names, objs):
                if not re.fullmatch(r"[A-Z][a-z]+", n): bad(f"{i}: name fmt {n}")
                if not re.fullmatch(r"[a-z]+", o): bad(f"{i}: obj fmt {o}")
                if low.count(n.lower()) != 1: bad(f"{i}: name count")
                if low.count(o) != 1: bad(f"{i}: obj count")
                if n.lower() in EXC_N or o in EXC_O: bad(f"{i}: excluded id")
                if any(o in m.lower() for m in names): bad(f"{i}: obj substring of name")
                if any(n.lower() in m.lower() for m in names if m != n): bad(f"{i}: name substring of name")
                if o in names or o.capitalize() in names: bad(f"{i}: obj equals name")
                sl = [s for s in ss if n in s]
                if len(sl) != 1: bad(f"{i}: name sentence"); continue
                s = sl[0]
                m = re.search(rf"\b(the|an|a) {o}\b", s)
                if not m or s.index(n) > m.start(): bad(f"{i}: name before object / article")
                else:
                    frames.add(s.replace(n, "{n}").replace(m.group(0), "{" + ("the" if m.group(1) == "the" else "a") + "}"))
                allnames.add(n); bnames.add(n); allobjs.add(o); bobjs.add(o)
            for s in ss:
                if not any(n in s for n in names):
                    if any(n.lower() in s.lower() for n in gen_b1.NAMES) or any(o in s.lower() for o in gen_b1.OBJS):
                        bad(f"{i}: filler has name/object")
            if r["order"] not in (0, 1): bad(f"{i}: order")
            idx = 0 if r["order"] == 0 else k - 1
            if r["asked"] != names[idx] or r["answer"] != objs[idx]: bad(f"{i}: asked/answer")
            if r["answer"] in q.lower(): bad(f"{i}: answer in question")
            tw = byid.get(r["twin"])
            if not tw or tw["twin"] != i or tw["pair"] != r["pair"] or tw["passage"] != p or tw["facts"] != f or tw["order"] != 1 - r["order"]:
                bad(f"{i}: twin")
            if r["pair"] != i.rsplit("-", 1)[0] or r["twin"] != r["pair"] + "-" + str(1 - r["order"]): bad(f"{i}: pair/twin ids")
            if r["order"] == 0:
                sizes[r["pair"]] = k
                if p in seen_pass: bad(f"{i}: dup passage")
                seen_pass[p] = i
            positions.add(idx)
        else:
            if not re.fullmatch(rf"b1-{b}-\d+-n", i): bad(f"{i}: id fmt")
            if r["pair"] != "" or r["twin"] != "" or r["order"] != 0 or r["facts"] != [] or r["answer"] is not None: bad(f"{i}: nosrc fields")
            if r["asked"].lower() in low: bad(f"{i}: asked in passage")
            toks = re.findall(r"[A-Za-z]+", p)
            pn = [t for t in toks if t in gen_b1.NAMES]
            po = [t for t in toks if t in gen_b1.OBJS]
            if not (2 <= len(pn) <= 5 and len(set(pn)) == len(pn) and len(po) == len(pn) == len(set(po))): bad(f"{i}: nosrc passage shape")
            if any(low.count(t.lower()) != 1 for t in pn + po): bad(f"{i}: nosrc counts")
            if any(a.lower() in b2.lower() for a in pn for b2 in pn if a != b2) or any(o in n.lower() for o in po for n in pn): bad(f"{i}: nosrc substring")
            if any(t.lower() in EXC_N for t in pn) or any(t in EXC_O for t in po): bad(f"{i}: nosrc excluded")
            if len(sents(p)) - len(pn) > 2: bad(f"{i}: nosrc filler")
            if p in seen_pass: bad(f"{i}: dup passage")
            seen_pass[p] = i
            for t in pn: allnames.add(t); bnames.add(t)
            for t in po: allobjs.add(t); bobjs.add(t)
    small = sum(1 for v in sizes.values() if v <= 3); large = sum(1 for v in sizes.values() if v >= 4)
    if len(sizes) != 225 or abs(small - large) > 1: bad(f"b{b}: size balance {small}/{large}")
    if positions != {0, 1, 2, 3, 4}: bad(f"b{b}: positions {positions}")
    if len(frames) < 8: bad(f"b{b}: frames {len(frames)}")
    if len(qframes) < 4: bad(f"b{b}: qframes {len(qframes)}")
    print(f"block{b}: real={len(real)} nosrc={len(nos)} names={len(bnames)} objects={len(bobjs)} frames={len(frames)} qframes={len(qframes)} small/large={small}/{large}")
    # determinism
    if [json.dumps(x) for x in gen_b1.build(b)] != [l.rstrip("\n") for l in open(path)]: bad(f"b{b}: not reproducible from generator")
if len(allnames) < 120 or len(allobjs) < 150: bad(f"pools {len(allnames)} {len(allobjs)}")
print(f"panel: names={len(allnames)} objects={len(allobjs)}")
if errs:
    print(f"{len(errs)} violations"); [print(e) for e in errs[:30]]; sys.exit(1)
print("validator passed")
