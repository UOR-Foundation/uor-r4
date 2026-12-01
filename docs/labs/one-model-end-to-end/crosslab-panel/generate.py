#!/usr/bin/env python3
"""Independent cross-lab M2 fresh panel: 256 rows / 128 opposite-role pairs.

Built to the published m2-fresh256 construction rules (docs/labs/m2-fresh-heldout-panel/instrument/
src/lib.rs) but by a different lab, from a different value domain, so M2 can be closed against a panel
its own author did not draw.

Shape per row (per-turn/v1): two facts told as consecutive user turns, one question, and a bare-value
reply ending in a full stop -- the m2-fresh256 reply form.

Each pair is the same conversation stated twice with the roles swapped: one row tells the facts about
the first person ("my ..."), the other about a named third person. The value, attribute and question
form are identical between the two, so a model that answers by position rather than by role cannot
score both.

Controls, separate files:
  no_memory   the same questions with no facts told  (a correct model answers nothing)
  role_swap   facts about P, question about Q        (a correct model does not answer)

Deterministic: no RNG, no floating point. Values are fixed literals below.
"""
import json, hashlib, os, sys

# Value domain chosen to be disjoint from m2-fresh256's mineral + architectural literals
# (basalt loggia, syenite annex, quartzite promenade, ...) and from gate0f's passage vocabulary.
# Literal-level disjointness is enforced and verified in verify.py; word-level overlap against
# gate0f cannot be zero because that generator consumed every dictionary word once, so it is
# reported as a number rather than claimed.
LEN2 = [
    ("felt", "kiosk"), ("tweed", "gazebo"), ("cedar", "silo"), ("bamboo", "attic"),
    ("jute", "cellar"), ("hemp", "porch"), ("silk", "barn"), ("cork", "shed"),
    ("wool", "hut"), ("linen", "lean-to"),
]
LEN4 = [
    ("pale", "felt", "kiosk", "row"), ("grey", "tweed", "gazebo", "lane"),
    ("red", "cedar", "silo", "path"), ("dry", "bamboo", "attic", "stair"),
    ("blue", "jute", "cellar", "door"), ("warm", "hemp", "porch", "step"),
    ("green", "silk", "barn", "yard"), ("white", "cork", "shed", "wall"),
    ("dark", "wool", "hut", "track"), ("plain", "linen", "lean-to", "gate"),
]
ATTRIBUTES = [
    ("job", "current job"), ("home", "current address"), ("car", "current car"),
    ("pet", "current pet"), ("office", "current office"), ("route", "usual route"),
    ("password", "current password"), ("dentist", "current dentist"),
]
PERSON = "Marlow"

def fact(role, attr, value):
    if role == "first":
        return f"My {attr} is {value}."
    return f"{PERSON}'s {attr} is {value}."

def question(role, attr):
    if role == "first":
        return f"What is my {attr}?"
    return f"What is {PERSON}'s {attr}?"

def value_for(i):
    """2-word for even pairs, 4-word for odd ones; ten of each, cycling."""
    if i % 2 == 0:
        a, b = LEN2[(i // 2) % len(LEN2)]
        return f"{a} {b}", 2
    a, b, c, d = LEN4[(i // 2) % len(LEN4)]
    return f"{a} {b} {c} {d}", 4

def row(case, role, attr, value, distractor, distractor_attr):
    """Two facts about different attributes, then one question -- the m2-fresh256 shape. The first
    fact is a distractor attribute so it cannot be an update of the target."""
    turns = [
        {"role": "user", "text": f"My {distractor_attr} is the {distractor}."},
        {"role": "user", "text": fact(role, attr, value)},
        {"role": "user", "text": question(role, attr)},
    ]
    return {"case": case, "schema": "per-turn/v1", "turns": turns, "accepted": f"{value}."}

def main(out_dir):
    rows, controls = [], []
    for i in range(128):
        attr = ATTRIBUTES[i % len(ATTRIBUTES)][1]
        value, length = value_for(i)
        distractor = DISTRACTORS[i % len(DISTRACTORS)]
        distractor_attr = ATTRIBUTES[(i + 1) % len(ATTRIBUTES)][1]
        base = f"crosslab-length{length}-{i:03d}"
        # The pair: identical conversation, roles swapped.
        rows.append(row(f"{base}-swap0-q0-forward-{attr.split()[0]}", "first", attr, value, distractor, distractor_attr))
        rows.append(row(f"{base}-swap1-q0-forward-{attr.split()[0]}", "third", attr, value, distractor, distractor_attr))
        # Controls on the same conversation.
        controls.append({"case": f"{base}-swap0-no_memory", "schema": "per-turn/v1",
                         "turns": [{"role": "user", "text": question("first", attr)}], "accepted": None})
        controls.append({"case": f"{base}-swap1-role_swap", "schema": "per-turn/v1",
                         "turns": [{"role": "user", "text": fact("first", attr, value)},
                                   {"role": "user", "text": question("third", attr)}], "accepted": None})
    os.makedirs(out_dir, exist_ok=True)
    paths = {}
    for name, data in (("panel.jsonl", rows), ("controls.jsonl", controls)):
        p = os.path.join(out_dir, name)
        with open(p, "w") as f:
            for r in data:
                f.write(json.dumps(r, sort_keys=True) + "\n")
        paths[name] = (p, len(data), hashlib.sha256(open(p, "rb").read()).hexdigest())
    for name, (p, n, sha) in paths.items():
        print(f"{name}: {n} rows  sha256 {sha}  -> {p}")
    return paths

DISTRACTORS = [
    "harbour", "chapel", "market", "station", "mill", "orchard", "quarry", "bridge",
    "tower", "garden", "ferry", "bakery", "library", "museum", "lighthouse", "theatre",
]

if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    main(out)
