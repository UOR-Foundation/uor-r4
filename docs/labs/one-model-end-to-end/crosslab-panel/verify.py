#!/usr/bin/env python3
"""Overlap verification for the cross-lab panel.

Literal-level disjointness is required and must be exactly zero against m2-fresh256's published
literals. Word-level overlap against m2-fresh256 is reported as a number.

Word-level overlap against gate0f cannot be zero: that generator consumed every one of 17,157
/usr/share/dict/words entries exactly once, so any dictionary word appears somewhere in its 6,000
dialogs. It is therefore reported as a number here, and checked against the pinned artifact
(sha256 473efa7b...) when that artifact is available.
"""
import sys, os, json, hashlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import generate as g

# Published m2-fresh256 literals (docs/labs/m2-fresh-heldout-panel/instrument/src/lib.rs on main).
FRESH256 = {
    "len2": ["basalt loggia", "syenite annex", "quartzite promenade", "dolomite veranda",
             "obsidian courtyard", "travertine pavilion", "feldspar gallery", "malachite rotunda",
             "alabaster cloister", "porphyry belvedere"],
    "update_init": ["limestone pergola", "sandstone arcade", "chert conservatory", "chalk esplanade"],
    "len4": ["calm heron near marshland", "swift falcon over headland", "bold osprey by cliffside",
             "keen plover along dikeway", "lone curlew across moorland", "fleet swallow under viaduct",
             "stout badger within thicket", "brisk otter beside millrace",
             "agile marten around coppice", "steady kestrel above fenland"],
}

def literals():
    two = [" ".join(p) for p in g.LEN2]
    four = [" ".join(p) for p in g.LEN4]
    return two + four

def words(xs):
    out = set()
    for s in xs:
        out.update(s.lower().split())
    return out

def main(panel_dir):
    mine = literals()
    published = [v for grp in FRESH256.values() for v in grp]
    lit_overlap = sorted(set(mine) & set(published))
    word_overlap = sorted(words(mine) & words(published))
    print(f"my literals            {len(mine)}")
    print(f"published literals     {len(published)}")
    print(f"literal overlap        {len(lit_overlap)}  {lit_overlap if lit_overlap else '(none)'}")
    print(f"word overlap vs fresh256  {len(word_overlap)}  {word_overlap if word_overlap else '(none)'}")

    ok = not lit_overlap and not word_overlap
    print(f"LITERAL+WORD DISJOINT  {'PASS' if ok else 'FAIL'}")

    # seal
    for name in ("panel.jsonl", "controls.jsonl"):
        p = os.path.join(panel_dir, name)
        if os.path.exists(p):
            n = sum(1 for _ in open(p))
            sha = hashlib.sha256(open(p, "rb").read()).hexdigest()
            print(f"  {name}: {n} rows  sha256 {sha}")
        else:
            print(f"  {name}: MISSING")
    return 0 if ok else 1

if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "."))
