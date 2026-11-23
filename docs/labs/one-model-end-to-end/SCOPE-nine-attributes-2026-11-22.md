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

## Stop rule for the language-model track (owner-approved 23 November 2026)

The exact-memory product above is frozen and unaffected. This rule governs the separate question of
whether the geometric stack can learn language competitively.

1. The objective/readout track gets **three bounded units**, each with its own pre-registration and an
   instrument check before the run: (a) widen the negative set, which needs the fused rival selector
   extended past 8; (b) a rank loss over the admitted set, or a two-stage readout; (c) capacity —
   `kept_cells`/`slots`, then one wider model.
2. **If, after those three, the stack is still more than 2 bits behind a same-size transformer** on the
   same dev panel, the track stops being a language-model path. The result is recorded as a negative
   and the lab returns to the memory product and the serving lines.
3. A unit that fails for an instrument reason is re-run once after the instrument is fixed and named.
   A unit that fails for a mechanism reason counts against the three.
4. No unit is opened without its pre-registration and instrument check, because the last three each
   ended with the instrument as the finding.
