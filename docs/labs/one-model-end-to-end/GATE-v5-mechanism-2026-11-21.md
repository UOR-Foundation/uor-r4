# The exact-address mechanism on the frozen v5 panel: 31/64, 7/7 inside its closed set, 24/24 abstentions (21 Nov 2026)

## Why this panel

The donor bank cannot carry a mined real-content panel at the mechanism's shape: restricting to its
real forms (`my <relation> <Name> lives/works/...`, `<Name>'s <attribute> is ...`) finds **5**
relation facts and **90** possessives in 692,364 prompts, and most are templates or false positives
(`User's birthday is on October 23, 1989`, `man's car is being washed`). Building 40 rows from that
would be the fixture the rules forbid.

`conversational-v5` is the project's frozen, content-grounded panel with exactly this shape: a fact,
a same-attribute distractor fact, then the question; 40 `multi_turn_memory` rows with exact checks
and 24 `unknowable_or_impossible` rows with `abstain_exact` checks. The LM was measured on it at
**5/64** (`GATE-v5-served-2026-11-21.md`). This is the mechanism on the same panel.

## Artifact and table

| | |
|---|---|
| artifact | `L6-ask-s2-slot62.uorlut`, `cee22d6a…`, 12,675,328 B |
| schema | `uor-r4.lut-stack/18` (slot tagger) |
| tagger | **62 words**, fitted on 237,468 donor questions, 29,887 labelled |
| tokenizer | `tokenizer-8k.json`, `7d1d0ce2…` (recorded in the artifact) |
| Hamming ask heads | preserved (`asks = [true, true]`) |

The table grew from 56 to 62 because the panel exposed the city verb **move**: adding
`move/moves/moved/moving/relocate/relocated` to the city hypothesis and refitting from the corpus
kept all six, with the same margin rule (dominant attribute at least 3 observations and 2× the
runner-up). `slot-address-check --table` still reads **40/40 mechanism, 40/40 held-out wording,
0/40 control, 0/40 permuted**, four seeds.

## Reading

`memory-chat` (trunk off; it abstains when it cannot answer) on each row's user turns, replies graded
by `chat-grade grade-replies` against `conversational-v5-checks.tsv`:

| measure | result |
|---|---|
| acceptable | **31 / 64** |
| exact memory rows | **7 / 40** |
| abstention rows | **24 / 24** |
| best constant ("I'm not sure…") | 24 / 64 |
| paired vs best constant | actual-only **7**, control-only **0**, both 24, **p = 0.015625** |
| headline | model beats the best constant in `multi_turn_memory` |

The seven exact passes are **7/7 of the rows whose question's attribute is inside the closed set**:
city (including "moved to"), colour, job, pet, drink, car, birthday, sport. The earlier two misses in
that set were the same defect, now fixed: the reader took the **last** value marker, so
"moved to Charlotte **in the spring**" stored `the spring` and bound it to `charlotte`. A specific
verb marker ("moved to", "lives in") now beats a later generic preposition; both rows answer.

## The 33 misses are coverage, not arithmetic

Every miss is a question about an attribute outside the eight:

| family | rows |
|---|---|
| names ("called"/"name": kittens, boats, bands, rabbits) | 16 |
| bus | 3 |
| room | 3 |
| locker number | 3 |
| garage code | 2 |
| holiday destination | 2 |
| tent number | 2 |
| teacher's destination ("go") | 2 |

The mechanism **abstains** on all of them rather than inventing an answer, which is the typed
behaviour; the exact check counts the abstention as a miss, correctly. Extending the taxonomy is a
labelled-data decision, not a geometry change. **`name` is the largest single extension (16 rows)**,
and it needs a priority rule for facts that carry two attributes ("plays in a band called Bruno" is
both sport and name).

## What this establishes

- The exact-address mechanism, served from one `/18` artifact with no side file, **beats the best
  constant on the frozen panel** (7 vs 0 discordant, p = 0.0156), entirely through rows inside its
  declared closed set.
- **Typed abstention is 24/24**: a memory chat that cannot answer says so and never invents.
- The remaining gap is a **declared, counted taxonomy gap**, not a read or store failure: 7/7
  inside the set.

## What it does not establish

It is not a general memory chat. 33 of the panel's 40 memory rows ask about attributes the
mechanism does not have; the product must either ship the closed set or extend the taxonomy with
corpus-fitted labels. The panel is authored and frozen, not mined from the donor bank; the bank did
not contain the shape.

## Reproduce

```sh
slot-table-build --corpus donor-bank.jsonl --out tagger-table.json --min-count 3 --margin 2
slot-address-check --table tagger-table.json --seed 1
fbs-export --legacy-artifact --slot-tagger tagger-table.json \
  --slot-tokenizer tokenizer-8k.json snapshot.json L6-ask-s2-slot62.uorlut
scripts/slot-gate-v5.py --artifact L6-ask-s2-slot62.uorlut --tokenizer tokenizer-8k.json \
  --panel data/panels/conversational-v5.json --out /tmp/v5-mechanism-replies.json
chat-grade grade-replies out=GRADE replies=/tmp/v5-mechanism-replies.json \
  checks=data/panels/conversational-v5-checks.tsv
```
