# claude-499 REPORT — U0 instrument gate and U1 ceiling probe [claude]

Bet 3 (local credit read). Run on Wick CPU, 4 pinned cores (24–27), nice 10, no GPU. U2 and U3 were not run.

## Negatives and limits
- **The butterfly-class map scores 16/24 on STRICT-FRESH-24, below the 17/24 gate. Under the ORDER (Amendment 1.1) this closes bet 3 on information at the native positions.** The read's own frames at those positions do not carry the asked actor's fact well enough for a map of Wq/Wk's own class to pick it out on new identities.
- The full-rank bilinear upper bound is no better on the strict panel: 13/24, with 6 of 12 order pairs. On TRAIN it fits 7,833/8,192, but on TRAIN-val (new identities, same templates) it reaches only 1,379/2,048 (67%). The maps fit identities and do not generalise to new ones.
- The native read is at chance everywhere: TRAIN 4,094/8,192, TRAIN-val 1,033/2,048, strict 12/24 with 0/12 order pairs, rephrased 16/32. Every article is exactly 4/8, which is the signature of a position preference, not a content read. Gold never ranks first among all visible entries in any set (0 rows).
- Per-article floors: strict 6/8 is met by 2 of 3 articles for the butterfly map (article 2 is 4/8) and by none for native or bilinear. Rephrased 5/8 is met by 1 of 4 articles for bilinear and by none for native or butterfly. Butterfly is 13/32 on rephrased.
- Two generator clarifications were committed before any TRAIN file existed (PROTOCOL clarifications 1 and 2: values drawn after the 400 candidate name pairs; the word list is the union of Wick's three system lists, with values of 2–12 letters). The first builds stopped at 294 and then 310 of 320 pairs for lack of values.
- `u1fit` and `u1score` are two invocations of one binary. This keeps the maps frozen and committed (local commit 4d36af312) before the sealed panels were opened. The protocol said "one run per unit".
- Stage 2 tok/s could not be read. Its `steps.log` has not written since 18:27Z (the process is alive at 100% CPU and 100% GPU), so every before/after rate reads 0 lines per minute. That is recorded, not interpreted.
- The panel builder that extended the value pool saw two lines of the name pool, which is a superset: it did not see the rows, the seed or the names drawn. A validator `__pycache__/` sits in the sealed dir outside `SHA256SUMS`.

## Panels
Rebuilt as `strict-fresh-20261205b` (see `docs/program/panels.md`). Validator against tokenizer a9fb13f7… and the repo: `SUMMARY pass=32 fail=0 unverified=0`.
- `strict-fresh-24.jsonl`: sha256 `4dab5f26…57b30a`, 13,920 B.
- `rephrased-fresh-32.jsonl`: sha256 `787e3284…a0fe8`, 22,968 B.
- Overlap with the withdrawn panel: 0 of 14 names and 0 of 14 values.
- The first build (`3362ab80…`, `fb43cf7d…`) is marked WITHDRAWN: its single-BPE check failed, and it was never read.

## TRAIN
`train.jsonl` sha256 `05237708…c6f64`, outside git. Its parts:
- 320 pairs, split 256/64.
- 8,192 TRAIN and 2,048 TRAIN-val prompts.
- 0 span rejections.

Exclusion overlaps are 0 for every source: both repo trees, the six dialog files and the panels. The other checks (`evidence/train-gen.json`):
- TRAIN/TRAIN-val word overlap: 0.
- Gated template verbs in the panels: 0.
- Template identity, rephrased: 0/32 rows equal any Tt.
- Template identity, strict: 24/24 rows equal T0. This is expected, because the strict panel uses the S25 form.

## U0 instrument gate: PASS (`evidence/u0.json`)
- (a) stage3: the native margins equal claude-491's on 24 of 24 elections, and the tally is 11/24.
- (b) stage3: R3 averaged is 24/24, with 12/12 order pairs.
- (c) stage5: `step_greedy` and `ButterflyV4Model::step` agree at 668 of 668 positions over 20 prompts.
- (d) stage5: the stored key equals `c_out[..64]` at value_step − 1 on 2,048 of 2,048 TRAIN-val prompts.

## U1 results (stage5, native positions; `evidence/u1-fit.json`, `evidence/u1.json`)

| | native | bilinear (full rank) | butterfly (Wq/Wk class) |
|---|---|---|---|
| TRAIN fit /8192 | 4,094 | 7,833 | 6,862 |
| TRAIN-val /2048 (T0/T1/T2/T3 of 512) | 1,033 (260/258/258/257) | 1,379 (318/341/377/343) | 1,347 (339/319/366/323) |
| STRICT-FRESH /24 (by article) | 12 (4/4/4) | 13 (4/5/4) | **16** (6/6/4) |
| strict order pairs, gold in both /12 | 0 | 6 | 6 |
| REPHRASED-FRESH /32 (by article) | 16 (4/4/4/4) | 18 (6/4/4/4) | 13 (4/4/4/1) |

Fit details:
- Bilinear: λ = 5.209. CG ran 4,261 iterations to a relative residual of 9.2e-11 (true residual 1.2e-10).
- Butterfly: the Adam loss at steps 0/500/1000/1500/2000 was 1.259, 0.821, 0.672, 0.605 and 0.533.
- At initialisation, the float sign agrees with the integer native margin on 2,048 of 2,048 TRAIN-val elections.
- `maps.bin` sha256 `d854c5c1210193cd998045d30b981066b4c6fedcbdf1791ae53bcee8223daf6f`.
- Binary sha256 `b3a1154f…c3d222b`.

## What it means (reading fixed in the ORDER)
The butterfly-class map scores 16/24, which is below 17. Bet 3 closes on information at the native positions: the key frame at value_step − 1 and the query at the assistant end. This is a closed configuration, not a closed mechanism (§4.1). The positions and the frame `n` are what was tested. U2 is not opened.
