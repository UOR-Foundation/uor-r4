# claude-506 REPORT — where the V4 trunk stands against count tables at equal tokens [claude]

**Outcome.** The unit has no pass/fail gate; it has one pre-registered reading, and it came out on the first branch: e = +0.031 bits per byte (paired band +0.026 to +0.035), which is at most 0.10 with the ±0.06 margin wholly inside. By the ORDER the model's embedding, head and loss carry what one token of context gives, the shortfall against the two-token table is use of more context, and **the computed-address context-row arm goes next**. Headline (blind M2 complete correct replies) unchanged: 21/128, bar 52/128. No sealed panel was opened. Three sub-reports of detail: `PROTOCOL.md` (U1), `REPORT-U3.md` (U3), evidence in `evidence/` and `u3-evidence/`.

All numbers are micro-BPB (millionths of a bit per byte) on DEV-tune, 10,807,417 targets, scored with bet 3's `claude500-q0`; bands are its record bootstrap. "Order N" means N tokens of context.

## Negatives first
1. **Neither model beats a count table of three tokens of context made from its own training tokens, and `c0` does not reach the two-token one** (`evidence/tally-*.json`).

| | model | order 1 | order 2 | order 3 | model − order 2 (paired band) | model − order 3 |
|---|---|---|---|---|---|---|
| `f0`, slice S735 (734,971,210 tokens) | 2,375,664 | 2,994,137 | 2,369,373 | 2,177,452 | +6,291 (+694 to +11,555) | +198,212 |
| `c0`, slice S250 (249,987,889 tokens) | 2,584,079 | 2,997,865 | 2,392,245 | 2,222,007 | +191,834 (+185,122 to +198,508) | +362,072 |

   On novel targets `f0` − order 2 is +27,142 (band +21,288 to +33,279) and `c0` − order 2 is +200,104. `f0`'s band against order 2 excludes zero: it is behind, by 0.006. The differences against order 3 are of point values; no paired band was computed for them.
2. **The earlier headline comparison mixed data sources.** The order-2 table counted on S735 is 0.365 worse than the published T2 (2,004,736, counted on the 2.09B-token reference TRAIN), so the pre-registered 0.10 rule fired and this is reported before any model comparison. Of the 0.371 by which `f0` trailed "the bigram", 0.365 is the table having other and more data; and T2 is a two-token table, not a one-token one. Three times more data of the same source moves the tables little (order 2: 2,392,245 on S250, 2,369,373 on S735).
3. **The U2 bins say little, and I chose them badly.** Each bin that "holds more than half of the gap" also holds nearly all the targets: position 129 and later is 96.8% of targets (`c0` +182,347 of +191,834; `f0` +5,297 of +6,290), and the (previous, target) pair occurs in the slice for 99.1% of `c0`'s targets (+203,512) and 99.6% of `f0`'s. Under the ORDER's rule those bins are named, and nothing follows from them beyond this: `c0`'s loss to the two-token table is **not** a rare-token or unseen-context loss (on the 94,599 targets whose pair never occurs in S250, `c0` is ahead by 11,678). For `f0` the small net is offsetting parts: behind where the previous token has 100 to under 1,000 counts per million (+35,675) and on 2 to 3 byte targets (+41,182), ahead where the previous token has 1,000 and over (−44,726) and on 1-byte targets (−46,430). Full tables: `evidence/u2-bins-*.json`.
4. **The zero-layer model is worse than the one-token table on all targets**: 3,028,415 against 2,997,865, e = +30,550 (band +25,564 to +35,259); top-1 18.05% against 18.44%. It is better on novel targets (−13,506, band −15,218 to −11,823).
5. **U3 did not run as first written.** The trainer has no CPU training path and its GPU path could not allocate at zero layers, so U3 ran on a rented pod from a copy of the trainer with six buffer sizes changed to "at least one element" (`u3-trainer/DIFF.txt`). The amendment was written into the ORDER and committed before the run, on the coordinator's ruling. The GPU kernels had never run at zero layers; what supports the run is a falling loss, the scorer's gate (b) on the saved model (2,000 of 2,000, no ties) and acceptance check (ii), which is loose: the trainer's own evaluation and the scorer differ by 104,358 on `z0`, inside the 305,504 they differ by on `c0`, but the two read differently framed DEV-tune files, so this bounds little.
6. **d is not the number the ORDER named.** The ORDER's d compares the zero-layer model with bet 3's `sk16` run at seed 20261128, which did not exist when U3 was read ("not available"). What is reported instead is z0 − `c0` = +444,336 (band +434,142 to +455,141). `c0` differs from `sk16` by the told-fact slice in its last stage, so this is a stand-in, not d.
7. **One model per cell.** `f0`, `c0` and `z0` are one seed and one saved state each; S250 was derived from `c0`'s command, and `c0` itself also read the told-fact slice, which S250 does not contain.

## What held
- The scorer rebuilt from #4551's source reproduces claude-500's `c0` and `f0` tallies and masses hashes (gate I1), and again after the zero-layer feature was added (`c0` masses `41862131…` exactly).
- Every count-table mass was recomputed by the U2 tool through a second code path (all 4,096 next tokens per distinct context) and equals the U1 tape on all 10,807,417 targets for the four tables checked.
- Top-1 (target is the first maximum in head-slot order): order 1 18.5% (S735) and 18.4% (S250); order 2 33.4% and 33.2%; `f0` 34.5%, `c0` 30.9% (claude-500), `z0` 18.1%. `f0` picks the right token slightly more often than its two-token table while trailing it by 0.006 in bits.
- Position between the one-token and two-token tables, (order 1 − model) / (order 1 − order 2): `f0` 989 per mille, `c0` 683 per mille.
- S250 matches bet 3's claude-505 PROTOCOL for the `sk16` arm: their 176,695 records in range less the 26 one-token records the trainer skips is S250's 176,669; the 29-token difference is 32 − 3, a file-header offset in how one range start is quoted (`PROTOCOL-U3.md` addendum). Bet 3's REPORT is to confirm it.
- On bet 3's clean records `f0` is ahead of the order-2 table by 15,119 (point values, no band).

## Reading (mine, beyond the ORDER's rule)
With no layers the trainer's embedding, head and loss get within 0.035 of what one token of exact context is worth, so the value path is not where the bits are lost. The six layers then buy 0.44 at 250M tokens (z0 to `c0`), and `f0` at 735M sits 0.62 below its one-token table, which is almost exactly the second token of exact context (0.62 in the tables) and none of the third (worth a further 0.17 to 0.19 in the tables). So the trunk today behaves like a learned two-token table that needs about 735M tokens to match what counting gives from the same tokens. That is the case for giving it exact addressed context rows instead of asking the layers to learn them. It is a reading of three models on one data source; it has not been tested by an intervention.

## What ran
- ORDER, fresh-context red team (FIX then GO, fixes applied before any run), PROTOCOL for U1; ORDER amendments for U3 before its run.
- U1 on Wick CPU (cores 12 to 15): eight table builds, 7 to 319 s each. U2 on Wick CPU: two bin runs, four top-1 runs, 2 to 160 s each.
- U3: one training run on Vast pod `vast-64314681`, 1,365 s, 249,021,440 tokens seen, 8,477,696 parameters, **$1.04**; pod deleted and confirmed gone. Scoring on Wick CPU.
- Crate change: non-default feature `butterfly-zero-layer-control` in `uor-r4-native-vector` with two tests; crate suite 165 of 165 with and without it.

## Deviations and disclosures
1. The unit number collides with another session's PR #4559 ("claude-506 + claude-507", task folder `end-to-end-integration`). Different folder, no file in common; the coordinator ruled (5 Dec 23:29Z) to disclose and not renumber.
2. The rebuilt scorer binary's hash differs from claude-500's (`4906d28b…` against `fa0f32b4…`); it reproduces claude-500's tallies and masses.
3. The ORDER put the zero-layer switch "behind `butterfly-research`"; that feature is on by default, so a separate non-default feature was used (noted in the ORDER before any run).
4. U3 amendments (negative 5): GPU pod instead of Wick CPU, and the trainer copy. The pool pod was busy with bet 3's timed runs, so a separate pod was rented; Vast supplied a two-GPU box and only GPU 0 was used.
5. The U2 tool copies two private functions (`adjusted_piece` from claude-500's scorer and the interpolation step from `uor-r4-discrete`) and keeps every gram instead of filtering to the query. The whole-tape equality is the check that the copies agree; the ORDER asked only for the first 2,000 targets.
6. The first launch of the four top-1 runs exited with a usage error (my instruction omitted `--name`) before writing anything; they were relaunched with the name added and nothing else changed (`evidence/run-506-u2b.sh`).
7. In the S250 order-2 top-1 run, 2 targets sit in a context whose maximum is tied; the tie rule decided them.
8. d was replaced by z0 − `c0` (negative 6). Differences against order 3 and on clean records are point values without bands.
9. The seven run-level deviations of U3 (watcher's pod delete done by hand two minutes late, an empty first upload, two extra fetched files deleted, timing under load, home paths written as `~`, 203 throwaway steps, the two-GPU box) are listed in `REPORT-U3.md`.
10. The runs were launched and their evidence committed by the device-side session of this thread (its commits carry its own co-author line). I checked the reported numbers against the committed JSON; wall times and the pod's deletion are its report.
11. I acted on coordinator relays (5 Dec 22:51Z, 22:56Z, 23:03Z, 23:29Z, 23:43Z). Casey's own words on renting were attached to the last one.
12. Tapes, slices and the `z0` model are on Wick under `/mnt/plexpool/uor-r4-archive/c506/out/`; none is in git.

## Decision
Proceed to the context-row arm under its own ORDER, red team and pod cost notice. Its bar at 250M tokens, as the coordinator approved: beat the two-token table counted on the same tokens, **2,392,245**, with the three-token table **2,222,007** reported beside it, on bet 3's three seeds, and beat bet 3's `sk64` arm by more than the seed spread. The rotor-state sign key stays a reported-only side arm.
