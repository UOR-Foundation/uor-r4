# The generalized memory: an open-relation store the model fills itself

22 November 2026. Status: working, measured. This removes the nine-attribute scaffold.

## What replaced the scaffold

The hybrid chat of `HYBRID-memory-chat-2026-11-22.md` sits a nine-attribute tagger in front of an
exact store, so it can only remember colour, city, job, pet, drink, car, birthday, sport and name.
This is the generalized form:

| part | file | what it holds |
|---|---|---|
| the store | `crates/uor-r4-integer/src/open_memory.rs` | `(entity, relation) -> value`, exact, any relation string |
| the tool | `crates/uor-r4-integer/src/bin/open-memory.rs` | JSONL `remember` / `recall` / `search` / `entities` / `forget` |
| the loop | `scripts/general_memory_chat.py` | the model chooses every write; the record is read each turn |

There is no tagger and no closed attribute set. The model names the entity and the relation; the
store verifies the pair exactly, so a lookup can never return another fact.

The read is the entity's **whole record**, not a single address. That decision is what makes the
design survive a language model: the model is free to phrase a relation slightly differently on two
occasions, and the reader still sees the fact, because it reads the entity's notes rather than an
address it had to reproduce from memory.

## The failure ladder, and what each fix bought

Each of these was measured, not assumed. The order matters: the earlier numbers are what the later
design had to beat.

| # | design | result | failure |
|---|---|---|---|
| 1 | JSON action in prose, permissive prompt | 6/9 eval | **invented values**: "The Great Gatsby", "peanuts", "123-ABC-789"; 1 remember for 8 facts |
| 2 | native function calling (`tools`) | 9/9 calls | **junk tokens** (`Алексанян`, `Почемучка`) in every reply; one arm wrote a fabricated passport number |
| 3 | JSON schema constrained decoding | 14/14 valid | no junk, but relation drift: wrote `meeting_with`, read `meeting_with_priya` |
| 4 | whole-record read | 2/9 | honest abstentions, but only 4 of 8 facts were written |
| 5 | keep tool traffic in history | 9/9 eval | writes and reads consistent |
| 6 | grounding guard | 8/8 stress | no fabricated writes, but a read could still be skipped (spare key) |
| 7 | notebook open each turn | 9/9, 8/8, 6/6 | reads can no longer be forgotten |

Two of these are worth naming separately, because they are defects a language model will reintroduce
if the guards are removed:

- **Native tool tokens are unusable on this server.** llama.cpp 0.8.0-dev with the Qwen2.5 template
  emits Russian and Chinese fragments into `content` on every tool-enabled request. Constrained JSON
  decoding (`response_format: json_schema`) has none, because the required shape is enforced by the
  grammar rather than requested in the prompt.
- **A model asked a question will write its guess into memory.** Asked *"Who do I call if the boiler
  breaks?"* it stored `boiler_service_contact = local heating engineer`; asked where the spare key
  was, it stored `neighbor's house`. The guard is that every word of a stored value must appear in
  what the user actually typed (`grounded()`); a value that does not is refused with a reason, and
  the model answers instead. Tool results are excluded from "what the user said", so a fact cannot
  be laundered back through an earlier recall.

## Measured results

Eight facts and thirty filler turns, dialogue trimmed to 3,000 characters, nine questions (one
unwritten). The model with no tools is the control in every row.

| suite | facts | gap | hybrid | model alone | what it probes |
|---|---|---|---|---|---|
| eval | 8 | 30 turns | **9/9** | 1/9 | the eight-attribute facts, unwritten question |
| stress | 6 | 25 turns + overwrite | **8/8** | 2/8 | overwrite, two entities with one relation, false premise, derived age |
| paraphrase | 5 | 30 turns | **6/6** | 1/6 | questions sharing no words with the fact ("who do I call if the boiler breaks?") |

The control's 1–2 passes are abstentions: with no store it says it has no access, which is honest
but useless for every fact question.

Writes were complete in every passing run (8 of 8, 7 of 7 including the overwrite, 5 of 5). No
invented value was stored in any run after the grounding guard, and the guard fired on real attempts
(`under the doormat`, `neighbor's house`).

## What the open notebook costs, measured

Reading only through model-chosen `recall` calls, the paraphrase suite scores **3/6**: the model
drifts on the entity name (`recall(spare_key_location)`, `recall(gym_locker)`, `recall(boiler_repair_serv)`)
and then reports the fact as absent. With the record in front of it, **6/6**.

So the trade is explicit: the open notebook buys reliability with a prompt that grows linearly in
the number of stored facts. For a conversation's notes (tens of facts) that is free. For thousands
it is not, and the next increment is retrieval over the store (the `search` action already exists and
returns whole facts verbatim) rather than injecting everything.

## The honest scope

This is a **generalized memory**, not a generalized model. It removes the nine-attribute
restriction: any relation works, and the facts above were invented by the test, not by the
architecture. What it does not do is reason, plan, or use tools other than memory; the language
layer is still a 14B, and the probe in `PROBE-scaling-2026-11-22.md` still stands for the geometric
stack.

## Reproduce

```bash
cd .worktrees/codex-read-binding
CARGO_TARGET_DIR=local/probe-target cargo build --release --locked -p uor-r4-integer --bin open-memory
CARGO_TARGET_DIR=local/probe-target cargo test --release --locked -p uor-r4-integer --lib open_memory

# the three suites (each needs the 14B on 127.0.0.1:8088)
python3 scripts/general_memory_eval.py       --out /tmp/opencode/general-memory-eval.json
python3 scripts/general_memory_stress.py     --out /tmp/opencode/general-memory-stress.json
python3 scripts/general_memory_paraphrase.py --out /tmp/opencode/general-memory-paraphrase.json

# the same suites with reads only through recall calls, for the 3/6 comparison
python3 scripts/general_memory_paraphrase.py --no-notebook
```

Tests: nine `open_memory` unit tests, including the record read, the word search, and the case that a
paraphrased relation is still found by reading the entity whole.

## Scaling: the notes are ranked, not dumped

The open notebook was the first design, and it does not scale. The second increment replaces "show
everything" with a bounded read: rank the store against the user's words, fill any shortfall with the
facts written most recently, and never send more than eight facts. Each record read also carries the
best matches from the whole store, so a fact written under a different entity name than the one
asked about is still in front of the model. `open_memory.rs` has `retrieve` (rare words weigh more,
words in most of the store weigh nothing) and `recent` (a rewrite moves a fact to the front).

Two hundred facts, then two thousand, from forty and four hundred fabricated people, each with a
phone number, an email, a birthday, an address and a job. Questions ask for facts under several
entities, so a single record read cannot carry the run.

| store | bounded notes | whole store | actions | tool-only | model alone |
|---|---|---|---|---|---|
| 200 facts | **9/9**, 5.9 K chars | 9/9, 14.9 K chars | 9/9, 5.5 K | 9/9 | 1/9 |
| 2 000 facts | **9/9**, 6.0 K chars | **0/9**, 0 chars | 9/9, 6.0 K | 9/9 | 1/9 |

At two thousand facts the whole-store prompt no longer fits the 8 K context: every request fails and
every answer is empty, in 0.5 s. The bounded modes answer at the same size as they did with two
hundred facts. The difference at two hundred is cost, not accuracy: 2.5× the prompt and 1.2–2× the
wall time for the same score.

## The two-call pipeline, and the negative it produced

Writing and answering in one call is where the 14 B is weakest: asked to choose between them, it
occasionally skips the write (a fact said in conversation never reaches the store) and occasionally
answers before reading. A pipeline gives each job its own call — extract the facts, then answer.

Extraction alone is reliable: five of five facts written, every run. Answering alone is not safe. With
the notes incomplete, a free-text answer call **invented facts**: asked what the user was allergic to
(on record as shellfish) it said peanuts, and asked for a car registration that was never stated it
answered "AB12 CDE". Neither answer abstained, and neither contained a value in the store.

So the shipped shape is extraction, then the **action loop** for the answer: the answering call must
consult the store, and a recall that finds nothing is a reason to abstain. That keeps the reliable
half and the safe half. A skipped write now returns a tool result that asks for the answer instead of
ending the turn on "Noted.", and a turn ending in "?" may not write at all — a question states no
fact, and writing one let the model answer its own guess.

## Entity names need the same guard as values

At scale, a new name drifts onto an old one. Asked about "Priya", the model wrote the fact to a
stored "Prisha Pereira" and **replaced that person's birthday** — silent corruption, not a wrong
answer. The guard is the value rule applied to the entity: the entity's words must appear in what the
user typed, or be the speaker ("user", "me"). A refused write says so and names the rule.

`grounded_entity` and `grounded` together mean the store can only hold what the user actually said,
about something the user actually named.

## Tests

Twelve `open_memory` tests: exact addresses, the record read, the word search, ranked retrieval with
a rare-word advantage and a stopword cut, the recency buffer including a rewrite, and forgetting.
201 library tests pass.

## Reproduce the scaling run

```bash
python3 scripts/general_memory_retrieval.py --facts 200  --out /tmp/opencode/ret200.json
python3 scripts/general_memory_retrieval.py --facts 2000 --out /tmp/opencode/ret2000.json
```

Modes: `pipeline` (default), `actions` (single-call protocol), `retrieve` (bounded notes), `notebook`
(every fact), `tool-only` (no notes), and the model alone.
