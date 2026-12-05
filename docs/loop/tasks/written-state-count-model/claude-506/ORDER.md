# claude-506 order — T0: where does the trained V4 sit between the one-token and two-token count tables, and why? [claude]

Roadmap item `written-state-count-model`; bet card `docs/program/bets/bet-q-quality-gate.md`. Parent result: claude-500 REPORT (Q0, PR #4551). Headline served: the project goal (language quality of the trained geometric line at laptop cost), not M2; this unit does not move the M2 number (21/128, bar 52/128). Assigned by the coordinator on 5 Dec 22:51Z ("draft … the best geometric trunk change that should beat bigram at equal tokens") and ruled at 22:56Z ("Yes, run the $0 decomposition unit first … Go."), under Casey's standing delegation of $0 research calls; I have the coordinator's relay, not Casey's own words. Lead: claude (formerly bet 4). The scaling axis (table size, claude-505) is the bet 3 lead's and is not touched here. First version written before any code or run (51ff3c628); this version follows the red team and is also before any code or run.

## A naming correction that changes the question (found by the red team, verified in the code)
In this repo a count table of "order N" conditions on **N tokens of context** (`ngram_count.rs`, `ngram_admitted`; claude-500 PROTOCOL line 71: "T2 … `N = 2`, two tokens of context"). So the table the programme has been calling "the bigram" (T2, 2.005 micro-BPB) conditions on two previous tokens: in the usual naming it is a trigram. The table that conditions on one previous token is KN N=1, 2.758. On claude-500's numbers `c0` (2.584) and `f0` (2.376) are already **ahead of the one-token table and behind the two-token table**. All of those tables counted 2.09B tokens against the models' 250M and 735M, so even that sentence is not yet an equal-tokens statement. This ORDER says "one-token table" and "two-token table" and never "bigram".

## Plain statement first
The assignment was to beat the count table the models lose to, at equal tokens. Before a trunk change, this unit measures three things on Wick CPU: the count tables recounted on the models' own tokens; where in the data the models lose to the two-token table; and whether the model's own one-token path (embedding, norm, head, loss, no layers) reaches the one-token table. **This is a measurement, not a search:** each part runs once and no outcome leads to a second variant of this unit.

Parameters, from `param_count` (the red team's computation, which corrects my first version): 10,863,104 = two embedding tables 8,388,608 + head side 89,088 (coarse centroids, head projections, final norm) + six layers 2,385,408, of which the product-key memory is 1,671,168 and everything else in the layers (butterflies, shift-mix, rotor, norms) is 714,240.

Known rivals, stated now: (a) data amount, data source (`proto2` against the reference TRAIN) and framing (framed records against plain text) all differ between the published tables and the models and move together; U1 removes all three at once and cannot separate them; (b) one seed for the layer control, so differences inside ±0.06 BPB (bet 3's power-gate spread) are not read; (c) a zero-layer model sees one token, so it cannot be expected to do better than the one-token table; it is not a test of the layers.

## Instrument (unchanged from claude-500)
The `claude500-q0` scorer source at PR #4551's head, DEV-tune only (2,670 records, 10,807,417 targets), its pre-gate and its record block bootstrap. Any model scored here gets its score scale k on a TRAIN-only slice before any DEV-tune number. A model that fails the pre-gate is "no result". DEV-test and every sealed panel stay sealed. `PROTOCOL.md` is committed before any DEV-tune number of this unit exists and pins every path, hash and command.

## U1 — count tables at equal tokens
`q0 kn` reads a whole TRAIN file, so PROTOCOL pins two record-aligned slice files of `proto2` TRAIN and their hashes: **S250**, the unique `proto2` records bet 3's `sk16` arm reads (the `c0` recipe without the told-fact slice), and **S735**, the unique records `f0` read. Each record is counted once however many stages re-read it; if training put loss on answer tokens only, PROTOCOL says so and the tables still count every token (stated beside the numbers). Tables at orders 0, 1, 2 and 3 on each slice, scored on DEV-tune. Reported: micro-BPB all and novel with bands; paired differences of `c0` and `f0` against the order-1 and order-2 tables of their slice; the same on bet 3's clean records; and for each model its position between the two tables, (order 1 − model) / (order 1 − order 2).
If an S735 table differs from the published table of the same order by more than 0.10 BPB, that data-source difference is reported before any model comparison.

## U2 — where the models lose to the two-token table (saved masses, no new model scoring)
From `full-f0.u64`, `full-c0.u64` and the U1 tapes: the signed per-target bit difference (model minus the order-2 table of its slice), summed per bin and given in micro-BPB of the total (shares can be negative or above the total; they are reported as signed amounts, not percentages). Counts are in the model's own slice. Bins, fixed here:
1. position of the target in its record: 1 to 8, 9 to 32, 33 to 128, 129 and later;
2. target token's count per million slice tokens: under 1, 1 to under 10, 10 to under 100, 100 to under 1,000, 1,000 and over;
3. previous token: is BOS; otherwise its count per million in the same five bins;
4. the pair (previous token, target) occurs in the slice: yes, no;
5. the two-token context (the two previous tokens) occurs in the slice: yes, no, not applicable (fewer than two previous tokens);
6. target byte length: 1, 2 to 3, 4 or more.
Also the top-1 rate of the order-1 and order-2 tables beside the models' (34.5% and 30.9%), from a small integer tool in this folder that uses the scorer's tie rule (first maximum slot) and is checked by reproducing the U1 target masses on the first 2,000 targets.
U2 has no gate. A bin holding more than half of the total gap is named; nothing else is claimed from it.

## U3 — the one-token path of the model
A zero-layer V4: input embedding, final norm, the 64 x 64 head, same loss (`HuiBelkinRescaledSquare`, k 64), optimiser settings, vocabulary table and tokenizer as bet 3's `sk16` arm, trained on the same records in the same order with seed 20261128, scored like `c0`. 8,477,696 parameters.
- Construction: a cargo feature that admits `layers = 0` (written as "behind the existing `butterfly-research` feature" in the red-teamed text; that feature is on by default, so the change uses its own non-default feature `butterfly-zero-layer-control` instead, which is stricter; made before any run) (the crate refuses it today, `butterfly_rotor_v4.rs:407`). Every existing test stays green and existing artifacts stay byte-identical. A unit test shows the model's scores do not change when earlier context tokens change. The scorer is rebuilt with the feature, so its hash differs from claude-500's; its gates (a) and (b) are re-run on `c0` and must reproduce claude-500's masses hash. No other crate change. (The first version's fallback, one layer with zeroed outputs, is dropped: it would need a weight freeze.)
- Compute: Wick CPU, or Wick's GPU only if free of Shannon and Stage work. No pod. If it cannot train at $0 within 8 hours, U3 stops and I ask the coordinator; U1 and U2 do not wait.

## Reading (fixed now)
Let e = (zero-layer V4) − (order-1 table on S250), micro-BPB, all targets. A branch is read only if e ± 0.06 lies wholly inside it.
- **e ≤ 0.10:** the model's embedding, head and loss carry what one token of context gives. What the models lack against the two-token table is use of more context, which is the layers' job. Next: the computed-address context-row arm.
- **e ≥ 0.25:** the value path, head or loss loses bits even with one token of context. Next: the head and loss first (bet 1's line); the context-row arm's ceiling is reduced by about e and its ORDER says so.
- **otherwise:** both are stated; the context-row arm goes first.
Reported beside it, with no branch: d = (zero-layer V4) − (bet 3's `sk16` run at seed 20261128, if it exists when U3 is read; else "not available"). d is what the trunk as a whole buys (memory, shift-mix, rotor and FFN together, components not separated).

## Approved to follow, not part of this unit
The computed-address context-row arm (rows looked up by the exact last 2, 3 and 4 token ids, added to the residual stream), with the rotor-state sign code as a reported-only side arm. Coordinator, 22:56Z: approved conditional on this unit; pod cost notice first, under about $50 needs no wait. Its falsifier was written against "the bigram"; its own ORDER will name the table by its context length, and I will put that choice to the coordinator before it is fixed.

## Constraints and conduct
Integer only in everything committed: no softmax, no matrix product, no dense MLP, no floats. No API key read or printed. No binaries, masses tapes or token files in git. One fresh-context red-team pass before any run (done 5 Dec about 23:05Z: FIX then GO; applied here: the order naming, the reading re-based on the one-token table, the unpaired `c0` comparator dropped, the empty override branch removed, numeric bins, record-aligned slices, the parameter split, the dropped fallback construction, the tie rule for top-1, the pre-gate "no result" case). REPORT negatives first; own fresh-context review; merge queue. Every deviation disclosed.

## Stop-and-ask (to the coordinator)
The saved masses or the `proto2` stream do not match the hashes in claude-500's REPORT and PROTOCOL; the scorer source differs from #4551's head; the rebuilt scorer does not reproduce `c0`'s masses hash; U3 cannot run at $0 in 8 hours; a result needs a measurement this ORDER does not name.
