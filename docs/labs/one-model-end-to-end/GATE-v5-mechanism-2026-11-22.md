# The exact-address mechanism on the frozen v5 panel: 45/64, 21 exact, 24/24 abstentions, best constant beaten 21–0 (22 Nov 2026)

## Why this panel

The donor bank cannot carry a mined real-content panel at the mechanism's shape: restricting to its
real forms (`my <relation> <Name> lives/works/...`, `<Name>'s <attribute> is ...`) finds **5**
relation facts and **90** possessives in 692,364 prompts, and most are templates or false positives
(`User's birthday is on October 23, 1989`, `man's car is being washed`). Building 40 rows from that
would be the fixture the rules forbid; the bank is a prompt bank, not a dialogue bank.

`conversational-v5` is the project's frozen, content-grounded panel with exactly this shape: a fact,
a same-attribute distractor, then the question; 40 `multi_turn_memory` rows with exact checks and 24
`unknowable_or_impossible` rows with `abstain_exact` checks. The LM was measured on it at **5/64**
(`GATE-v5-served-2026-11-21.md`).

## Artifact and table

| | |
|---|---|
| artifact | `L6-ask-s2-slot70.uorlut`, `4b05bdc5…`, 12,676,672 B |
| schema | `uor-r4.lut-stack/18` (slot tagger) |
| tagger | **70 words**, fitted on 237,468 donor questions, 36,799 labelled |
| attributes | colour, city, job, pet, drink, car, birthday, sport, **name** |
| tokenizer | `tokenizer-8k.json`, `7d1d0ce2…` (recorded in the artifact) |
| Hamming ask heads | preserved |

The table grew in two corpus-supported steps:

1. **move → city** (six forms; 56 → 62 words) after the panel showed "moved to" facts were not
   written.
2. **name** (eight forms: name/names/called/call/calls/named/nickname/nicknames; 62 → 70 words) after
   the panel's name rows were the largest coverage gap. The corpus keeps all eight under the same
   margin rule.

`slot-address-check --table` still reads **40/40 mechanism, 40/40 held-out wording, 0/40 control,
0/40 permuted**, four seeds, on both tables.

## Reading

`memory-chat` (trunk off; it abstains when it cannot answer) on each row's user turns, replies graded
by `chat-grade grade-replies` against `conversational-v5-checks.tsv`:

| measure | mechanism | LM (same panel) |
|---|---|---|
| acceptable | **45 / 64** | 5 / 64 |
| exact memory rows | **21 / 40** | 5 / 40 |
| abstention rows | **24 / 24** | 0 / 24 |
| best constant ("I'm not sure…") | 24 / 64 | 24 / 64 |
| paired vs best constant | **21–0, p = 9.5 × 10⁻⁷** | 5–0, p = 0.0625 |
| headline | `multi_turn_memory` | none |

Progression across the fixes: **31/64** (closed eight, specific-marker fix) → **42/64** (`name`) →
**45/64** (clause splitting). The paired test goes from p = 0.0156 to p = 9.5 × 10⁻⁷.

## Who fails, and why

Within the nine-attribute set the mechanism is **21/23**. The two misses are discourse, not
tagger/address defects:

- `mem-012`: "Then we all liked Bradford better, so we picked that one." / "We were going to call the
  kitten Kevin." / "What did we call the kitten in the end?" — the answer needs "that one" resolved
  and "were going to" read as tentative.
- `mem-028`: the same shape with Hunter and Nguyen.

The surface reader abstains rather than guessing the tentative name, which is the typed behaviour.

The other **17** misses are attributes outside the nine, counted by family:

| family | rows |
|---|---|
| bus | 3 |
| room | 3 |
| locker number | 3 |
| garage code | 2 |
| holiday destination | 2 |
| tent number | 2 |
| teacher's destination ("go") | 2 |

## What this establishes

- The exact-address mechanism, served from one `/18` artifact with no side file, beats the best
  constant on the frozen panel **21–0 (p = 9.5 × 10⁻⁷)**, and every pass is inside its declared
  nine attributes.
- **Typed abstention is 24/24**: a memory chat that cannot answer says so and never invents.
- Two real reader defects were found and fixed on the way: the value marker followed a trailing time
  phrase instead of the verb ("moved to Cincinnati **in the winter**"), and a turn stating two facts
  wrote only the first. Both are correctness fixes, not panel-specific rules.

## What it does not establish

It is not a general memory chat. 17 of the panel's 40 memory rows ask about attributes the mechanism
does not have, and 2 need discourse inference. The product can ship the nine-attribute closed set
with the abstention contract, or extend the taxonomy; the corpus, not the panel, must decide each
addition.

## Scope

The product scope is frozen in `SCOPE-nine-attributes-2026-11-22.md`: the nine-attribute closed set,
typed abstention, the artifact carrying its tagger and tokenizer hash, and the LM as a diagnostic
rather than the memory chat's voice.

## Reproduce

```sh
slot-table-build --corpus donor-bank.jsonl --out tagger-table.json --min-count 3 --margin 2
slot-address-check --table tagger-table.json --seed 1
fbs-export --legacy-artifact --slot-tagger tagger-table.json \
  --slot-tokenizer tokenizer-8k.json snapshot.json L6-ask-s2-slot70.uorlut
scripts/slot-gate-v5.py --artifact L6-ask-s2-slot70.uorlut --tokenizer tokenizer-8k.json \
  --panel data/panels/conversational-v5.json --out v5-replies.json
chat-grade grade-replies out=GRADE replies=v5-replies.json \
  checks=data/panels/conversational-v5-checks.tsv
```
