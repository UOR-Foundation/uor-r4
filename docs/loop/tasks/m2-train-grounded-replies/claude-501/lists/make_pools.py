#!/usr/bin/env python3
"""Deterministic A2/H2 pool split for claude-501 (integer/string only, no floats).
Inputs : nouns-vet.txt (one word per line, extractor SINGLE_BPE_FILE output)
         names-vet.txt (name n_tokens final_id token_ids, extractor NAME_GROUPS_FILE output)
Outputs: vetted-*.txt, pool-{a2,h2}-{nouns,names}.txt, POOLS-SHA256SUMS
Rules  : nouns distinct. names: drop any whose token-id sequence is a prefix of another
         candidate's (Carl/Carla, Rob/Robert), drop words that are also common nouns or
         month/colour/virtue words (AMBIG), drop any name equal to a vetted noun.
         pool = parity of first byte of sha256("claude501-pools-v1:"+word): even A2, odd H2."""
import hashlib, sys
AMBIG = {"Will","Mark","Rose","June","April","Grace","Faith","Holly","Olive","Violet","Amber",
         "Crystal","Ruby","Hazel","Jade","Iris","Bill","Rod","Pat","Gene","Gail","Dick","Hank",
         "Wade","Reed","Drew","Ray","Gus","Max","Jack","Kent","Mack","Mel","Fay","Clark","Carter",
         "Mason","Morgan","Kelly","Lee","Claude","Willa","Penny","Sue","Lance","Grant","Miles"}
def pool(w): return "a2" if hashlib.sha256(("claude501-pools-v1:"+w).encode()).digest()[0]%2==0 else "h2"
nouns = sorted(set(l.strip() for l in open("nouns-vet.txt") if l.strip()))
names = []
for l in open("names-vet.txt"):
    p = l.split()
    if len(p)==4: names.append((p[0], tuple(p[3].split(","))))
def prefix_of_other(t, allt): return any(o!=t and len(o)>len(t) and o[:len(t)]==t for o in allt)
allt = [t for _,t in names]
keep = [(n,t) for n,t in names if not prefix_of_other(t,allt) and n not in AMBIG and n.lower() not in nouns]
out = {}
out["vetted-nouns.txt"] = nouns
out["vetted-names.txt"] = [n for n,_ in keep]
for k in ("a2","h2"):
    out[f"pool-{k}-nouns.txt"] = [w for w in nouns if pool(w)==k]
    out[f"pool-{k}-names.txt"] = [n for n,_ in keep if pool(n)==k]
sums=[]
for f,v in out.items():
    open(f,"w").write("\n".join(v)+"\n")
    sums.append(hashlib.sha256(open(f,"rb").read()).hexdigest()+"  "+f)
sums.append(hashlib.sha256(open(__file__,"rb").read()).hexdigest()+"  make_pools.py")
open("POOLS-SHA256SUMS","w").write("\n".join(sums)+"\n")
print("\n".join(f"{f}: {len(v)}" for f,v in out.items()))
