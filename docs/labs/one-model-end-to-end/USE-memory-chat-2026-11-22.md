# Using the memory chat (22 Nov 2026)

This is the shipped minimal chat model: a conversation against an exact per-conversation store, with
a corpus-fitted tagger. It answers from what the conversation stated, copies the value verbatim, and
says it does not know rather than inventing. It does not generate free text.

## Build

```sh
cargo build --release --locked -p uor-r4-integer --features serving-wasm --bin memory-chat
```

## Run

The product is one artifact and one tokenizer. A durable copy is on the pool:

```sh
D=/mnt/plexpool/uor-r4-corpus/runs/20261122-slot-name
./target/release/memory-chat \
  --artifact "$D/L6-ask-s2-slot70.uorlut" \
  --tokenizer "$D/tokenizer-8k.json"
```

| file | sha256 |
|---|---|
| `L6-ask-s2-slot70.uorlut` | `4b05bdc534492395efa9dd8f3a4dfb398d7e9332c84e8d87f364b30d9ad976a4` |
| `tokenizer-8k.json` | `7d1d0ce286ad0ed190272410d6add285a2d74f3be09ce05342b3d3ef8547603b` |

The artifact records the tokenizer hash; a tokenizer that does not hash to it is refused. The tagger
is inside the artifact, so no `--table` file is needed. `--trunk` adds the generated model as a
fallback and is a diagnostic only; it is not part of this product.

## Input

One utterance per line. A line ending in `?` is a question; anything else is a fact.

Facts it reads, for the nine attributes
(colour, city, job, pet, drink, car, birthday, sport, name):

```
My pen pal Michael lives in Bart.
My cousin Maurice lives in Britain.
My neighbour Kenneth has a kitten called Barbara.
My brother Shannon plays in a band called Bruno.
My grandpa's boat is called Karen, and my uncle's boat is called Tyler.
```

- A turn may state several facts; clauses are read in order.
- Re-stating a slot replaces it: `Michael moved to Lisbon.` wins over the earlier city.
- A sentence may open with the name: `Michael lives in Bart.` is read, not skipped.
- A question may use different wording from the statement: `Where does Michael reside?` reads the
  same city slot as `lives`.

Questions:

```
Where does Michael live?
What is my neighbour Kenneth's kitten called?
What is Michael's favourite colour?
Which bus does my sister take?
```

## Output

| line | meaning |
|---|---|
| `assistant: noted (michael / city)` | a fact was written |
| `assistant: Bart` + `[michael / city]` | the value copied from the store |
| `assistant: I don't know that. [michael / colour]` | a formed address with no value (typed abstention) |
| `assistant: I don't know that.` | the question is outside the store's scope |

## A worked conversation

`example-memory-chat.txt` in this folder:

```
user: My pen pal Michael lives in Bart.
assistant: noted (michael / city)
user: My cousin Maurice lives in Britain.
assistant: noted (maurice / city)
user: Where does Michael reside?
assistant: Bart
  [michael / city]
user: Which town does my cousin Maurice live in?
assistant: Britain
  [maurice / city]
user: My neighbour Kenneth has a kitten called Barbara.
assistant: noted (kenneth / name)
user: What is my neighbour Kenneth's kitten called?
assistant: Barbara
  [kenneth / name]
user: Michael moved to Lisbon.
assistant: noted (michael / city)
user: Where does Michael live now?
assistant: Lisbon
  [michael / city]
user: What is Michael's favourite colour?
assistant: I don't know that. [michael / colour]
user: Which bus does my sister take?
assistant: I don't know that.
```

## Field test

A 14-turn conversation across all nine attributes, with forms the frozen panel does not use:

```
My sister's name is Dana.
Dana works as a nurse.
Our neighbour Tomas drives a Volvo.
Tomas was born in March.
Dana plays tennis.
What does Dana do for work?      -> a nurse
What car does Tomas drive?       -> a Volvo
When was Tomas born?             -> March
What sport does Dana play?       -> tennis
Where does Dana work?            -> a nurse
What is Dana's favourite colour? -> I don't know that. [dana / colour]
Dana moved to Oslo.
Where does Dana live?            -> Oslo
What is Tomas's pet called?      -> I don't know that. [tomas / name]
```

All intended reads passed: possessive facts, sentence-initial names, paraphrases, an overwrite, a
typed abstention and an out-of-scope question.

## Limits

- Nine attributes only. A question about a bus, a room, a locker number, a garage code, a holiday,
  a tent number or a teacher's destination abstains; those are new attributes, not read failures.
- The store is per conversation. Each process starts with an empty store.
- Two discourse forms are not read: "we picked that one" and "we were going to call it Kevin"; the
  surface reader abstains rather than guessing the tentative name.
- "Where does X work?" answers the **job** value: the closed set has one `job` attribute and does not
  separate the job from its workplace.
- A name binds to the mention in the statement. "My sister's name is Dana" answers "What is my
  sister's name?" but not "What is Dana's name?"; there is no identity link between the mention and
  the name value.
- No open-ended generation. For that, the LM line would have to be reopened with a fair run and a
  gate; it is not part of this product.

## Gate

The product's frozen-panel reading and the command that reproduces it are in
`GATE-v5-mechanism-2026-11-22.md`; the contract and limits are in
`SCOPE-nine-attributes-2026-11-22.md`.
