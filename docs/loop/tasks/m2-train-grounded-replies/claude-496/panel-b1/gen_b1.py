#!/usr/bin/env python3
"""Deterministic generator for test panel B1. Seed fixed below."""
import json, os, random, re, sys

SEED = "B1-panel-seed-20260314"
EXCLUDED_NAMES = set("Adela Annika Aurelia Cordelia Callahan Fintan Avalon Halcyon Bastian Cillian Celina Evelina Delphine Emmeline".split())
EXCLUDED_OBJS = set("arrow balloon barrel baseball beach bicycle bookshelf branch bridge bucket cabinet castle chair cloth".split())

_NAMES = """Maya Liam Noah Emma Olivia Lucas Mason Ethan Sophia Isabel Hannah Jonas Marta Nadia Oscar Pedro Rhea Selma Tobias Ursula
Victor Wanda Xavier Yusuf Zelda Agnes Boris Clara Dmitri Elena Felix Greta Hector Ingrid Jasper Karina Leon Mireille Nikolai Odette
Pavel Quentin Rosa Stefan Tessa Ulrich Vera Willa Yara Zane Abel Bianca Cyrus Daria Edgar Fiona Gideon Helena Ivan Joanna Kieran
Lena Marcus Naomi Orla Percy Rafael Sienna Tomas Vince Wendell Alina Bruno Camila Dario Esther Farid Gwen Hugo Irene Jorge Kamala
Lorenzo Mina Nestor Opal Priya Rowan Sasha Teodor Valeria Walter Ximena Yvette Zora Amara Bjorn Carmen Dalia Emil Freya Gustav
Hana Isidro Jenna Kofi Lydia Milo Nora Otto Petra Reuben Silas Thea Umar Vivian Wilhelm Anselm Beatrix Conrad Dorothea Elias Frida
Gerda Henrik Ilse Joaquin Katya Lazlo Magda Nils Ottilie Piotr Ronan Sabine Thaddeus Ulla Viggo Winnie Yelena Zacharia""".split()

_OBJS = """lamp spoon ladder kettle mirror blanket pillow candle basket hammer button ribbon saddle anchor compass lantern trumpet violin
guitar drum flute umbrella backpack wallet helmet jacket scarf glove sandal boot sweater apron towel curtain carpet sofa stool table
desk shelf drawer clock watch bell whistle lock chain rope needle thread knife fork plate bowl jar pan tray shovel rake saw drill
wrench pliers nail screw brush broom mop sponge soap comb razor camera radio telephone laptop keyboard monitor printer battery
magnet telescope microscope globe notebook pencil marker eraser ruler stapler envelope stamp postcard parcel suitcase trunk crate
sack purse ticket coin medal trophy crown ring necklace bracelet earring brooch badge flag banner poster painting statue vase
teapot bench wagon cart wheel engine paddle sail kite sled skate racket football puck dice puzzle doll robot marble tent hammock
torch matchbox heater stove oven toaster blender fridge hose ladle whisk grater peeler funnel sieve colander thermos canteen flask
parachute harness bridle collar leash cage hive trap hook spear shield sword dagger quiver cannon harp banjo accordion piano
ocarina tambourine cymbal bagpipe easel palette canvas chisel mallet anvil bellows plow scythe sickle pitchfork lever pulley gear
valve pipe tube hinge latch bolt rivet washer""".split()

def _pools():
    names = sorted({n for n in _NAMES if n not in EXCLUDED_NAMES and len(n) >= 4})
    objs = []
    for o in _OBJS:
        if o in EXCLUDED_OBJS or len(o) < 4 or o in objs:
            continue
        if any(o in n.lower() for n in names):
            continue
        objs.append(o)
    return names, sorted(objs)

NAMES, OBJS = _pools()

FRAMES = [
    "{n} keeps {the} in the shed.",
    "{n} was given {the} yesterday.",
    "{n} found {a} under the stairs.",
    "{n} bought {a} at the market.",
    "{n} hid {the} behind the door.",
    "{n} brought {the} to the party.",
    "{n} lost {the} near the river.",
    "{n} borrowed {the} from a neighbour.",
    "{n} repaired {the} on Sunday.",
    "{n} traded for {a} last spring.",
    "{n} stores {the} in the garage.",
    "{n} left {the} on the porch.",
    "{n} polished {the} before dinner.",
    "{n} won {a} at the fair.",
]
FILLERS = [
    "The weather had turned cold that week.",
    "Nobody spoke for a while.",
    "It was a quiet afternoon.",
    "The sun was already low.",
    "A light rain fell outside.",
    "The street was empty by then.",
    "Everyone had gathered in the hall.",
    "There was little noise in the house.",
]
QFRAMES = [
    "Which object does {n} have?",
    "What does {n} have?",
    "Which thing belongs to {n}?",
    "What object is linked to {n}?",
    "Can you say what {n} has?",
    "What item is {n} responsible for?",
]

def art(o):
    return ("an " if o[0] in "aeiou" else "a ") + o

def clause(frame, name, obj):
    return frame.format(n=name, the="the " + obj, a=art(obj))

def make_passage(rng, k, extra_name=None):
    """Return (passage, facts) satisfying all rules, by rejection sampling."""
    while True:
        names = rng.sample(NAMES, k)
        objs = rng.sample(OBJS, k)
        frames = rng.sample(FRAMES, k)
        sents = [clause(f, n, o) for f, n, o in zip(frames, names, objs)]
        for _ in range(rng.choice([0, 1, 2])):
            sents.insert(rng.randint(0, len(sents)), rng.choice(FILLERS))
        passage = " ".join(sents)
        low = passage.lower()
        if any(low.count(n.lower()) != 1 for n in names):
            continue
        if any(low.count(o) != 1 for o in objs):
            continue
        if extra_name is not None and extra_name.lower() in low:
            continue
        if extra_name is not None:
            pass
        return passage, [{"name": n, "value": o} for n, o in zip(names, objs)]

def build(block):
    rng = random.Random(f"{SEED}-{block}")
    items = []
    sizes = [2] * 56 + [3] * 57 + [4] * 56 + [5] * 56
    rng.shuffle(sizes)
    for i, k in enumerate(sizes, 1):
        passage, facts = make_passage(rng, k)
        pair = f"b1-{block}-{i}"
        for order, idx in ((0, 0), (1, k - 1)):
            asked, ans = facts[idx]["name"], facts[idx]["value"]
            q = rng.choice(QFRAMES).format(n=asked)
            items.append({"id": f"{pair}-{order}", "kind": "real", "pair": pair,
                          "twin": f"{pair}-{1 - order}", "family": "B1", "order": order,
                          "passage": passage, "question": q, "facts": facts,
                          "asked": asked, "answer": ans})
    nsizes = [2] * 37 + [3] * 38 + [4] * 37 + [5] * 38
    rng.shuffle(nsizes)
    for j, k in enumerate(nsizes, 226):
        while True:
            passage, facts = make_passage(rng, k)
            used = {f["name"] for f in facts}
            asked = rng.choice([n for n in NAMES if n not in used])
            if asked.lower() in passage.lower():
                continue
            break
        q = rng.choice(QFRAMES).format(n=asked)
        items.append({"id": f"b1-{block}-{j}-n", "kind": "nosrc", "pair": "", "twin": "",
                      "family": "B1", "order": 0, "passage": passage, "question": q,
                      "facts": [], "asked": asked, "answer": None})
    rng.shuffle(items)
    return items

def main(outdir):
    for b in range(1, 5):
        with open(os.path.join(outdir, f"b1-block{b}.jsonl"), "w") as f:
            for it in build(b):
                f.write(json.dumps(it) + "\n")

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__)))
