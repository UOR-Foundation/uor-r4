# claude-520 order — is the context-row table too small, or are the rows too weak? [claude]

Parent: claude-508 REPORT (PR #4565). Written and pushed before the tool is run on any tape. Approved by the coordinator (relay 6 Dec 2026 11:41Z: "Yes, run the $0 collided-vs-uncollided split. Pre-register what each outcome means ... and what it unlocks"), not by Casey's own words. The chief architect's thread (11:44Z) asked for the same split, reported as "X against the two- and three-token tables on uncollided windows only". Headline served: the project goal (language quality of the trained geometric line at laptop cost). It moves no milestone number and opens no sealed panel. Cost: $0, CPU on Wick, no training, no pod.

## Plain statement
claude-508's context-row arm ended 0.021 bits per byte behind the two-token count table and 0.19 behind the three-token one, on all three seeds. Its table has 262,144 rows per window length, and the training slice holds 1.75M, 15.1M and 39.4M distinct windows of two, three and four tokens, so most rows are written by many windows. The REPORT left three explanations: (a) the table is too small, (b) a row of 30 numbers read through the same head cannot hold what a count table holds per context, (c) the budget was too short. This unit splits the gap that already exists, on tapes that already exist, by how much of its rows each target's window owns. If the arm matches the count tables where a window owns its rows and loses only where it does not, (a) holds and a bigger or better-hashed table is the next arm. If the arm is behind even where a window owns its rows, a bigger table alone will not close the gap.

## Measurement (fixed here)
Tool: `split/` (`claude520-split`), integer only, two unit tests, each shown red once by a planted defect (the collision test with the collision rule switched off; the share test with the smaller share replaced by the larger). The window rule and the collision rule are claude-508 `collide`'s, copied, and the tool refuses to run if its window rule gives rows other than the model's (`ContextRowHistory`).

Inputs, all on Wick, none in git: `S250.tokens.u16` (claude-506 slice), DEV-tune tokens, the id-bytes file claude-506's U2 used, the three claude-508 X tapes (seeds 20261128, 20261205, 20261206), and claude-506's S250 two-token and three-token table tapes. Also run, reported only: the S tape (seed 20261128) and bet 3's `sk16` tapes of seeds 20261205 and 20261206 (a model with no rows, as the control for what the classes do by themselves).

Per window length n = 2, 3, 4, each DEV-tune target gets one class from the n tokens before it:
- **collision class**: no window / absent from the slice / holds both rows / holds one / holds none, where a row is "held" unless another slice window with that row has a larger slice count;
- **share class** (windows that occur in the slice): the window's slice count as a share of the summed slice counts of every slice window on the same row, at each of its two rows; the class is by the smaller share: under 10%, 10 to under 50%, 50 to under 90%, 90% and over;
- the collision classes again inside five slice-count bins (1, 2 to 3, 4 to 15, 16 to 63, 64 and over).

Per class: targets, bytes, bits of the model, of the two-token table and of the three-token table; D2 and D3 (model minus table) in the bin and as a share of the total. Micro-BPB, truncated.

**Checks before reading** (each a stop): (1) the tool's total model bits equal the `bits_q12` in claude-508's tally JSON for that tape, and its total table bits equal claude-506's; (2) for each n, absent, "holds none" plus absent-and-both-collided, and the position count reproduce `claude-508/evidence/collide.json`.

## Reading rule (fixed here; point values, since the tool has no bootstrap)
Let **O3** be the three-token targets whose window's smaller row share is 90% or over ("owns its rows"), and **L3** those under 10%. Both must hold at least 50,000 targets, or the rule is unread and I say so.
- **A, table size is the cause:** D3 in bin on O3 is at or below zero on all three seeds. The arm equals the three-token table where the table is not crowded. Unlocks: an ORDER for a larger or multi-probe table arm, priced, sent to the coordinator and the chief architect.
- **B, table size is part of it:** D3 on O3 is above zero on all three seeds, and D3 on L3 minus D3 on O3 is at least +0.050 on all three seeds, and the same sign holds between "holds none" and "holds both" inside at least three of the slice-count bins that have 10,000 targets or more in both classes. Unlocks: a larger-table arm may be proposed, but only with the size of the remaining gap on O3 stated as what it cannot fix; the zero-layer run the trunk plan names goes first.
- **C, table size is not the cause:** D3 on L3 minus D3 on O3 is under +0.050 on all three seeds. Crowding does not explain the gap; no larger-table arm is proposed from this unit. Row capacity and budget remain.
- Anything else (seeds disagree, or B's count-bin condition fails): **mixed**, reported as such, no arm proposed.
The same three quantities for n = 2 against the two-token table (D2 on O2 and L2) and for n = 4 against the three-token table are reported beside, not ruled on.

## What this cannot show (said before the numbers)
- The classes are not a random split. A window that owns its rows is a frequent window, where both the tables and any model do best. The `sk16` control tape shows how much of a class difference appears in a model with no rows at all; the count-bin condition in B is there for the same reason. Neither makes this an experiment: only a run with a larger table tests size directly.
- "Owns its rows" is by training counts in the slice. The model was trained on the same slice in three stages; the counts are not the number of gradient steps a row received.
- A target's three lengths are classed separately. A target that owns its three-token rows may have lost its four-token rows; the joint table shows the targets where every length holds both rows.
- It says nothing about budget, (c).

## Stop and ask
If a check fails, or the tapes on Wick do not hash to the values in claude-508's and claude-506's evidence, stop. No second rule is added after the numbers are seen.

## Amendment 1 (6 Dec 2026, about 12:05Z, AFTER the first read; the rule is unchanged)
The fresh-context review of the first REPORT found a defect in the tool, inherited from claude-508 `collide`: the two probes of a window length address the same block of 262,144 rows (`row_of_code`), but the tool kept the probes apart, as if each had its own block. So a row's tenants that arrive by the other probe were not counted, and "holds its row" and the row share were overstated. That is not the measurement written above ("another slice window with that row", "every slice window on the same row").
- The tool now pools both probes on a row (default). `--per-probe` reproduces the first version. A third unit test covers a tenant that arrives by the other probe, shown red once by restoring the per-probe index.
- The six runs are repeated with the pooled tool. The classes, the reading rule, the 50,000 floor and the branches are exactly as written above; no number in the rule moves.
- The first-version outputs stay in `evidence/per-probe/` and the REPORT gives both readings.
- Check (2) changes, since `collide.json` has the same defect: the pooled runs must give the same "no window" and "absent" counts as `collide.json`, a "holds none" count at or above the per-probe one, and one `--per-probe` run must reproduce the first JSON exactly apart from the new `row_tenants` field. Check (1) is unchanged.
- claude-508's reported collision fractions (5.6%, 35%, 57%) are per-probe and so understated; the pooled fractions are reported here as an erratum to it.
