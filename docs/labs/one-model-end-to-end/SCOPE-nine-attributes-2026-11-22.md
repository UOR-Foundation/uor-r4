# Product scope: the nine-attribute exact-memory chat (22 Nov 2026)

## The product

`memory-chat` serving one `uor-r4.lut-stack/18` artifact. The artifact carries the trunk, the
Hamming ask heads, the fitted word table and the tokenizer's SHA-256; the conversation's facts are
session state. This is the minimal chat model the mechanism line set out to build.

## The contract

1. **Answer only from the store.** A question is answered by forming `(entity, attribute)`, reading
   the exact slot, and copying the value verbatim. Nothing is generated.
2. **Nine attributes**, each a corpus-fitted word table:
   `colour, city, job, pet, drink, car, birthday, sport, name`.
3. **Latest write wins.** A turn may state several facts; clauses are read in order. Re-stating a
   slot overwrites it, as a later turn should.
4. **Typed abstention.** A formed address with no value, or a question the store cannot address,
   answers "I don't know that." It never falls through to the generated trunk by default.
5. **The trunk is a diagnostic, not the voice.** `--trunk` is opt-in for the LM gate and is not
   part of the product path. The LM is below the abstention constant on the frozen panel
   (5/64 vs 24/64) and produced prompt echoes at 0.22 epochs.
6. **One state.** The tagger and the tokenizer hash ride the artifact; a tokenizer that does not
   hash to the recorded one is refused. No side file is required.

## The measured gate

Frozen `conversational-v5`, 64 rows, deterministic checks, `memory-chat` through
`L6-ask-s2-slot70.uorlut` (`4b05bdc5…`), trunk off:

| measure | result |
|---|---|
| acceptable | **45 / 64** |
| exact memory rows | **21 / 40** |
| abstention rows | **24 / 24** |
| best constant | 24 / 64 |
| paired vs best constant | **21–0, p = 9.5 × 10⁻⁷** |
| inside the nine attributes | **21 / 23** |

The generated 40-row recombination panel remains the unit test: **40/40** mechanism and held-out
wording, **0/40** count-table control, **0/40** permuted values, four seeds.

## Declared limits

- **17 exact rows are out of scope**: bus, room, locker number, garage code, holiday destination,
  tent number, teacher's destination. These are new labelled attributes, not read failures.
- **2 exact rows need discourse inference**: "we picked that one" and "we were going to call it
  Kevin" require resolving a reference or reading a tentative as tentative. A surface reader that
  guessed would name the wrong kitten; the mechanism abstains, correctly for its contract.
- The store is per conversation. The mechanism is not a general language model and makes no
  open-ended-generation claim.

## Reopening bar

A new attribute enters only when the corpus supports it: the word's dominant attribute has at least
3 observations and 2× the runner-up in `slot-table-build`, and the four-seed `slot-address-check`
gate stays 40/40 mechanism and held-out wording, 0/40 control and permuted. A discourse capability
enters only with its own frozen panel and a control it beats; it does not enter because one panel
row asks for it.

## The LM decision

**The LM stays a diagnostic and leaves the product path.** The reasons are measured, not
aesthetic:

- On the same frozen panel it scores **5/64**, all five echo-of-stated-value, with **0/24**
  abstentions; the best constant scores 24/64. It is below the control.
- Its 0.22-epoch samples echo the prompt and loop (`samples.md`), which is the same failure on real
  dev prompts.
- A fair run is 2–4 epochs. At the measured 0.72 s/step and 36.7k steps per epoch that is roughly
  7 h per epoch, 14–29 h for a fair attempt. Before that, the teacher/non-echo/novelty gate and a
  saved DEV split must exist, because the last DEV panel died with its pod.

The checkpoints, the parity instrument (session vs reference 24/24) and the export path stay. They
are useful for a future LM attempt and they are cheap to keep. The LM is reopened only if
open-ended chat becomes a product requirement, with a pre-registered gate and a fair budget; it is
not reopened to improve the memory chat's numbers, which it does not.

## Reproduce

```sh
python3 scripts/slot-gate-v5.py --artifact L6-ask-s2-slot70.uorlut \
  --tokenizer tokenizer-8k.json --panel data/panels/conversational-v5.json --out v5-replies.json
chat-grade grade-replies out=GRADE replies=v5-replies.json \
  checks=data/panels/conversational-v5-checks.tsv
```

Evidence: `GATE-v5-mechanism-2026-11-22.md`; artifacts and report in
`runs/20261122-slot-name/` on the pool.

## The language-model track does not stop (owner, 23 November 2026)

The owner has withdrawn the stop rule that previously stood here. The owner's words: "we are not giving
up on the geometric language model track no matter what - that is the track, that is the entire project,
if we cannot accomplish it then the project fails."

What that changes, and what it does not:

- **Withdrawn:** any rule that ends the track, or reclassifies the stack as "not a language-model path",
  on the basis of a measurement. Results are now inputs to prioritisation, never an exit.
- **Kept:** pre-registration and instrument checks before each run, because four consecutive units
  ended with the instrument as the finding. The discipline protects the track from false negatives; it
  no longer doubles as a verdict.
- **Changed:** every gate becomes "what to fix next", with a stated target and the next lever behind it,
  rather than pass/fail on the project.

The ladder of levers, in order, each with the evidence that put it there:

1. **Training signal width.** The loss constrains 8 of 256 admitted candidates and the metric ranks
   8,192: 0.1% of the vocabulary against 100%. Unit (b), the listwise hinge, is in flight.
2. **Readout capacity.** Writer admission (`kept_cells` 8 of 256 cells, `slots` 32) bounds what any
   objective can rank. Next after the signal.
3. **Capacity and scale.** Width 256 / 6 layers / 6.3 M parameters, and 0.23 epochs. Both are far below
   what the task may need; neither has been varied at a fixed budget yet.
4. **Kernels.** 42 k tokens/s at micro-batch six, ~9.5 ms per layer, 1,536 threads in the scan: real
   headroom, measured, and behind the learning questions because speed without the right signal is
   wasted.
5. **Data and curriculum.** 0.23 epochs on one split; no curriculum; the opening rows behave oddly at
   wider rival sets and are unexplained.

The track continues through all five. A negative on any one of them is a fact about that lever, not about
the project.
