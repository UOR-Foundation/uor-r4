# claude-506 order — T0: where does the trained V4 lose to the bigram table? [claude]

Roadmap item `written-state-count-model`; bet card `docs/program/bets/bet-q-quality-gate.md`. Parent result: claude-500 REPORT (Q0, PR #4551): `f0` scores 2.376 micro-BPB on DEV-tune, 0.36 to 0.39 behind a Kneser–Ney bigram table (T2, 2.005). Headline served: the project goal (language quality of the trained geometric line at laptop cost), not M2; this unit does not move the M2 number (21/128, bar 52/128). Assigned by the coordinator on 5 Dec 22:51Z ("draft … the best geometric trunk change that should beat bigram at equal tokens") and ruled at 22:56Z ("Yes, run the $0 decomposition unit first … Go."), under Casey's standing delegation of $0 research calls; I have the coordinator's relay, not Casey's own words. Lead: claude (formerly bet 4). The scaling axis (table size, claude-505) is the bet 3 lead's and is not touched here. Written before any code or run.

## Plain statement first
Before anyone changes the trunk, this unit measures whether the gap to the bigram table is in the trunk at all. Two facts make that an open question. About 0.8M of `f0`'s 10.86M parameters are in its six layers (the rest are the two embedding tables and the product-key memory), and the last token already reaches the head as an exact address through the embedding. Three measurements, all on Wick CPU, decide what the next unit is. **This is a measurement, not a search:** each part runs once, and no outcome leads to a second variant of this unit.

Known rivals, stated now: (a) T2 counted 2.09B tokens and the models read 250M and 735M, so part of the gap may be data; (b) the models trained on framed records and are scored on plain text; (c) one seed per model, so differences under bet 3's power-gate spread (0.06 BPB) are not read.

## Instrument (unchanged from claude-500)
The `claude500-q0` scorer source at PR #4551's head, DEV-tune only (2,670 records, 10,807,417 targets), its pre-gate and its record block bootstrap. Any model scored here gets its score scale k on a TRAIN-only slice before any DEV-tune number, as there. DEV-test and every sealed panel stay sealed. `PROTOCOL.md` is committed before any DEV-tune number of this unit exists and pins every path, hash, command and the items marked "PROTOCOL" below.

## U1 — the equal-tokens bigram
`q0 kn` at highest order 2 on the models' own training stream (`proto2` TRAIN): once on the tokens `c0`'s recipe read and once on the tokens `f0` read (unique tokens, each counted once; PROTOCOL pins the exact token ranges from the two run reports). Orders 1 and 3 are reported beside it. These tables see the same framing as the models. Reported: micro-BPB all and novel with bands; paired differences `c0 − T2@c0` and `f0 − T2@f0`; the same on bet 3's clean records (no shared 64-token window).

## U2 — breakdown of the saved masses (no new model scoring)
From `full-f0.u64`, `full-c0.u64` and the U1 tapes, the per-target bit difference (model minus equal-tokens bigram), summed and as a share of the total gap, by:
1. position in the record: targets 1 to 8, 9 to 32, 33 to 128, 129 and later;
2. target token frequency in the model's TRAIN stream, in ten equal-mass bins;
3. whether the pair (previous token, target) occurred in the model's TRAIN stream, and the previous token's count in four bins;
4. target byte length: 1, 2 to 3, 4 or more.
Also the top-1 rate of the equal-tokens bigram on all targets, beside the models' (34.5% and 30.9%). If the scorer cannot print a table's top-1, a small integer tool in this folder computes it from the same tables and is checked by reproducing T2's masses hash on the first 2,000 targets.
Bins are fixed here; no bin is added or merged after a number is seen.

## U3 — the layer control
One model whose only route from the last token to the head is the model's own value path: input embedding, final norm, the 64 x 64 head, same loss (`HuiBelkinRescaledSquare`, k 64), same optimiser settings, vocabulary table and tokenizer as `c0`, trained on the same TRAIN stream and token budget as bet 3's `sk16` arm (the `c0` recipe without the told-fact slice), seed 20261128, then scored like `c0`.
- The crate refuses zero layers (`butterfly_rotor_v4.rs:407`). PROTOCOL fixes the construction before any run, in this order of preference: (i) a flag behind the existing `butterfly-research` feature that admits `layers = 0`, with every existing test green and artifacts of existing models byte-identical; (ii) one layer with its memory read, shift-mix, rotor and FFN outputs held at zero by construction. Whichever is used is checked by a unit test that the model's scores do not change when earlier tokens of the context change.
- Compute: Wick CPU or Wick's GPU only if it is free of Shannon and Stage work. No pod. If neither construction can train 250M tokens at $0 within 8 hours, U3 stops and I ask the coordinator; U1 and U2 do not wait for it.
- Comparator: bet 3's `sk16` three-seed mean if it exists when U3 is read, else `c0` (2.584 all), stated beside the number. The control has about 8.5M parameters against 10.86M.

## Reading (fixed now)
Let d = (layer control) − (six-layer comparator), micro-BPB, all targets.
- **d ≤ 0.10:** the six layers add almost nothing to language modelling at this size. The gap is in the value path, head and loss. Next: the head and loss go to bet 1's line, and the computed-address context-row arm follows as the trunk-side candidate.
- **d ≥ 0.30:** the layers work and are the lever. Next: a unit that raises operator freedom (more butterfly factors per map, or quaternion 4-blocks), before the context-row arm.
- **between:** both; the context-row arm goes first.
- **Overriding all three:** if `f0` is already ahead of the equal-tokens bigram on all targets with the paired band excluding zero, say so first; the target moves to the order-3 table and the reading above is applied against it.
- U2 has no gate. It is read for where the gap concentrates; a share above 50% in one bin of one breakdown is named, and nothing else is claimed from it.
- If U1's table at `f0`'s tokens differs from T2 (2.09B tokens) by more than 0.10 BPB, the data confound is larger than the model gap's band and is reported before the model comparison.

## Approved to follow, not part of this unit
The computed-address context-row arm (rows looked up by the exact last 2, 3 and 4 token ids, added to the residual stream; falsifier: beat the equal-tokens bigram on three seeds and beat bet 3's `sk64` arm by more than the seed spread), with the rotor-state sign code as a reported-only side arm. Coordinator, 22:56Z: approved conditional on this unit; pod cost notice first, under about $50 needs no wait. It gets its own ORDER.

## Constraints and conduct
Integer only in everything committed: no softmax, no matrix product, no dense MLP, no floats. No API key read or printed. No binaries, masses tapes or token files in git. A crate change, if (i) is used, is limited to the research-feature flag and its test. One fresh-context red-team pass before any run; REPORT negatives first; own fresh-context review; merge queue. Every deviation disclosed.

## Stop-and-ask (to the coordinator)
The saved masses or the `proto2` stream do not match the hashes in claude-500's REPORT and PROTOCOL; the scorer source differs from #4551's head; U3 cannot run at $0 in 8 hours; a result needs a measurement this ORDER does not name.
