# claude-508 REPORT — computed-address context rows in the V4 trunk [claude]

Run under `ORDER.md` and `PROTOCOL.md` (with amendments 6a, 6b and the S build notes, all pushed before the runs they govern). Three arm-X runs and one side-arm run, each once, no rerun, no flag changed. Integer only. No model, tape or token file is in git. Numbers are micro-BPB on c420 DEV-tune (10,807,417 targets, 2,670 records) from bet 3's `claude500-q0` scorer at k = 0 (picked by `scale` on the last 64 TRAIN records for every model, before any DEV-tune number); bands are the record bootstrap, 1,000 resamples, seed 4390. "Diff" is the model minus the other, so a positive number means the model is worse.

## Negatives first
**Erratum (6 Dec 2026, from claude-520):** the collision fractions in negative 4 below (5.6% / 35% / 57%) were counted per probe, although both probes of a length share one block of rows. Counted on the shared rows they are 8.9% / 41.1% / 61.9%. The correction strengthens negative 4 and changes no other number here. See `../claude-520/REPORT.md`.

1. **The arm does not beat the two-token count table. Rule (1) fails on all three seeds, so by the ORDER the arm is closed at this size and budget.** D2 is +0.021 bits per byte with its whole band above zero on every seed.
2. **It captures none of the third token's value**, the target the coordinator named (6 Dec 02:28Z): c = −0.13 on all targets and −0.41 on novel targets (below zero means the arm is still behind the two-token table). It is 0.19 behind the three-token table.
3. **It is worse than the two-token table where memorising cannot help.** On novel targets D2 is +0.058. On targets whose two-token context never occurs in the training slice (94,590 targets) the seed-20261128 model is +0.237 behind the table inside that bin,.
4. **The table is heavily over-subscribed, as the ORDER's last rival feared.** 35% of DEV-tune three-token windows and 57% of four-token windows have both of their rows also held by a more frequent training window (5.6% for two-token windows). Every one of the 786,432 rows is non-zero in every final model, and every row changed between stage 1 and the final, so the "share of non-zero rows" the PROTOCOL promised says nothing about use.
5. **Side arm S (rows addressed by 18 carry signs) is worse than X by 0.115** at the same seed (band +0.111 .. +0.120).
6. **No model answers a prompt.** Eight everyday dev prompts through the ordinary client: neither X model tried (seeds 20261128 and 20261205) nor the plain `sk16` control (seed 20261205; no `sk16` file of seed 20261128 existed) answers any of them. All 24 replies are printed below. The trainer's report fields say the same in every run of both arms: `m2_active_complete` 0 of `m2_rows` 256, `e4_strict_total` 0, `e4_compat_total` 0.
7. **A bug of mine reached the pod.** The first throwaway trained and saved, then crashed in the post-run replay step: one engine was built with moments not shaped for the table. Neither the 185 crate tests, the parity gate nor the code review exercised that path. One line fixed it (`92e7c8ee9`, amendment 6b); the cubin and so every trained bit are unchanged, and the identity run was repeated on the fixed binary. It cost one 9-minute throwaway.
8. **Rule (2) is pending: there is no `sk64` tape I could hash.** Bet 3's lead sent three interim `sk64` values at 10:59Z (kept in `evidence/closing/c505-controls/bet3-interim-note-20261206T1059Z.txt`); their REPORT with tape hashes is not out. The `sk16` tape for seed 20261128 did not exist when X was read, so that seed has no paired `sk16` difference.

## Result
| model | seed | all | all band | novel | novel band |
|---|---|---|---|---|---|
| **X** (context rows) | 20261128 | **2,414,484** | 2,377,941 .. 2,448,211 | 2,663,565 | 2,631,130 .. 2,691,952 |
| **X** | 20261205 | **2,413,053** | 2,375,868 .. 2,446,915 | 2,664,245 | 2,631,054 .. 2,693,370 |
| **X** | 20261206 | **2,413,654** | 2,376,524 .. 2,447,752 | 2,664,574 | 2,632,018 .. 2,693,469 |
| X after stage 1 (100M tokens) | 20261128 | 2,511,613 | 2,475,314 .. 2,547,413 | 2,780,868 | 2,748,411 .. 2,809,276 |
| S (state-addressed rows) | 20261128 | 2,529,758 | 2,495,318 .. 2,562,787 | 2,756,351 | 2,724,649 .. 2,784,636 |
| bet 3 `sk16` (no rows) | 20261205 / 06 | 2,557,737 / 2,556,856 | | 2,779,404 / 2,778,440 | |
| bet 3 `sk64` (interim note) | 128 / 05 / 06 | 2,545,565 / 2,547,791 / 2,547,225 | | | |
| S250 one-token table | | 2,997,865 | | 3,129,730 | |
| S250 two-token table | | 2,392,245 | | 2,606,061 | |
| S250 three-token table | | 2,222,007 | | 2,465,344 | |

Paired differences, all targets (novel in brackets):

| seed | D2 = X − two-token | D2 band | D3 = X − three-token | D3 band | X − `sk16` same seed |
|---|---|---|---|---|---|
| 20261128 | +22,239 (+57,504) | +16,543 .. +27,796 (+52,326 .. +62,800) | +192,477 (+198,221) | +184,879 .. +200,316 (+190,124 .. +206,410) | no tape |
| 20261205 | +20,808 (+58,184) | +15,038 .. +26,340 (+53,009 .. +63,283) | +191,046 (+198,901) | +183,344 .. +198,845 (+190,794 .. +207,153) | −149,305 .. −140,101 (−118,848 .. −112,032) |
| 20261206 | +21,409 (+58,513) | +15,735 .. +26,783 (+53,602 .. +63,729) | +191,647 (+199,230) | +184,295 .. +199,336 (+191,668 .. +207,219) | −147,652 .. −138,569 (−117,338 .. −110,545) |

- **Rule (1):** fails on all three seeds. **Branch: "(1) fails": the arm is closed at this size and budget. No second size, no second address.**
- **Rule (2): pending**, as the ORDER says when the `sk64` tapes are missing. The interim values from bet 3's lead put max X = 2,414,484 below min `sk64` = 2,545,565, a gap of 0.131, with X at 34,456,064 parameters against `sk64`'s 34,750,976. It funds nothing either way, since (1) failed.
- **Share of the third token's value:** c = (2,392,245 − X) / 170,238 = −0.131, −0.122, −0.126; mean **−0.126**. Novel (denominator 140,717): −0.409, −0.413, −0.416; mean **−0.413**.
- Seed spread of X: 1,431 micro-BPB.
- Clean records (1,545 records without a found training window): X all 2,797,619 / 2,800,074 / 2,800,836; S 2,888,985; `sk16` 2,912,311 (seed 20261205) and 2,912,989 (seed 20261206). The tally does not pair on the mask, so no paired clean numbers; in point values X is about 0.113 better than `sk16` on clean records, against 0.144 on all.
- Stage 1 to final at seed 20261128: 2,511,613 to 2,414,484. The model was still improving by about 0.1 over the last 150M tokens. `sk16` moved 2,644,232 to 2,557,737 (seed 20261205) over the same span.
- Two-token-context bins (claude-506's U2 tool, seed 20261128 against the two-token table): context present in S250 (10,710,157 targets) X is +21,755 in bin; context absent (94,590 targets) X 2,924,629 against 2,687,670, +236,959 in bin; record-start positions (2,670 targets) X is far better (11.25M against 25.80M), the only one of these three bins where X wins. In the tool's other binnings X is also ahead of the two-token table on positions 1 to 8 of a record (2,530,011 against 2,837,533), where the previous-token and target pair never occurs in the slice (3,207,677 against 3,830,329), on one-byte targets (3,592,455 against 3,778,382), and on targets under 1 per million (3,375,490 against 3,786,149) and at 1,000 per million and over (2,591,114 against 2,642,805); it is behind in every other bin (`evidence/closing/u2/`).
- S against X, same seed, paired: +110,716 .. +119,642 all, +89,785 .. +95,878 novel. S has no same-seed `sk16`; against the other seeds' `sk16` point values it is about 0.027 better.

## What the numbers support, and what they do not
- Supported: adding rows addressed by the exact last 2, 3 and 4 tokens moves this trunk from 0.165 behind the two-token table to 0.021 behind it, at equal tokens and at a parameter count under `sk64`. It is the largest single gain the V4 line has shown at 250M tokens (0.143 to 0.145 over `sk16`, bands above).
- Not supported: that the trunk uses more than two tokens of context. The arm lands next to the two-token table and nowhere near the three-token one.
- Three explanations remain and this unit cannot separate them: (a) **table size**, since the three- and four-token blocks hold 15.1M and 39.4M distinct training windows in 262,144 rows each; (b) **row capacity**, since a row is 30 numbers fanned out by fixed signs and read through the same head, where a count table stores a whole next-token distribution per context; (c) **budget**, since the score was still falling. The ORDER forbids a second size or address inside this unit, and I have not run one.
- State addresses (S) carry about a fifth of what token addresses carry (0.027 against 0.143 over `sk16`). Read plainly: at this budget the first layer's carry signs are a much weaker context key than the tokens themselves.
- The reply-form check the chief architect's red team asked for shows no loss of the answer sentence relative to the control, because the control has no answer sentence either. Free-run counts are in the Runs list below.

## The eight replies, in full (greedy, cap 48 tokens, `uor-chat --butterfly-v4`)
Newlines inside a reply are shown as `⏎`. Files: `evidence/closing/replies/`.

**01-hello** — Hello!
~~~~text
X 20261128    | The main trade-offs. ⏎  ⏎ ### 1. The Sync (revealDevices)
X 20261205    | **Selection** (the `close()` | `config.py` ⏎  ⏎ ```python ⏎ from dat
sk16 20261205 | **Create a Telected **10–2000 **1120 | 1700 | 1000 | 1
~~~~

**02-arith** — What is 2 + 2?
~~~~text
X 20261128    | The main \(x\) is a subset of \(\triangle ABC\), ⏎ \[ ⏎ \frac{1}{2}\right).
X 20261205    | \boxed{\text{(A) } \frac{1}{2}\right). ⏎ \] ⏎  ⏎ Since \(\sqrt{1
sk16 20261205 | \[ ⏎ \boxed{ ⏎ \text{The paragraph }(1,0), ⏎ \] ⏎ so ⏎ \[ ⏎ \boxed{\frac{1}{2
~~~~

**03-qa** — What is the capital of France?
~~~~text
X 20261128    | The main trade-offs. ⏎  ⏎ ### 1. The Sync (revealDataService.csv`, `float`
X 20261205    | \[ ⏎ \boxed{ ⏎ \begin{gathered} ⏎ \text{Let }A=(0,0),\quad B=(1,0),\quad
sk16 20261205 | The complexity.
~~~~

**04-told-one-turn** — My current job is azure orchard. What is my current job?
~~~~text
X 20261128    | \boxed{100}
X 20261205    | \boxed{ ⏎ \begin{gathered} ⏎ \text{Let }A=(0,0),\quad B=(1,0),\quad ⏎ \f
sk16 20261205 | ```python ⏎ from </li>
~~~~

**05-told-three-turns** — (three turns) job azure orchard; lives in violet hillside; What is my current job?
~~~~text
X 20261128    | \boxed{100}
X 20261205    | \boxed{ ⏎ \begin{gathered} ⏎ \text{Let }A=(0,0),\quad B=(1,0),\quad ⏎ \f
sk16 20261205 | ```python ⏎ from </li>
~~~~

**06-rust** — Write a Rust function that adds two numbers.
~~~~text
X 20261128    | \[ ⏎ \boxed{ ⏎ \begin{gathered} ⏎ \text{Let }A\text{ is the midpoint of \(AB\), and
X 20261205    | \[ ⏎ \boxed{ ⏎ \begin{gathered} ⏎ \text{Let }A=(0,0),\quad B=(1,0),\quad
sk16 20261205 | \[ ⏎ \frac{\sqrt3}{2}\right). ⏎ \] ⏎  ⏎ \[ ⏎ \boxed{\text{(a_i\), so
~~~~

**07-story** — Tell me a short story about a dog.
~~~~text
X 20261128    | The main trade-offs. ⏎  ⏎ ### 1. The Sync () => {
X 20261205    | **Selection** (the `close()` | `config.py` ⏎  ⏎ ```python ⏎ from dat
sk16 20261205 | **Settings** — **“I’m a “transforms. ⏎ - **Prammatically:** “I’d
~~~~

**c1-near-job** — What is my current job? (nothing told)
~~~~text
X 20261128    | \boxed{100}
X 20261205    | \[ ⏎ \boxed{ ⏎ \begin{gathered} ⏎ \text{Let }A=(0,0),\quad B=(1,0),\quad
sk16 20261205 | ```python ⏎ from ====================================
~~~~

The seed-20261128 X model gives `\boxed{100}` to all three job prompts, including the one where nothing was told; the seed-20261205 X model and the control give unrelated text. Runs of spaces are shortened to two here.

## Cost of the rows
| | X | `sk16` |
|---|---|---|
| parameters | 34,456,064 (23,592,960 in the table, 68%) | 10,863,104 |
| file | 68,920,388 B | 21,734,468 B |
| bytes read per token for the rows | 360 (six rows of 30 `i16`) | 0 |
| training tokens/s, one RTX 5090, by stage | 39,422 / 39,624 / 40,116 (seed 128) | 40,213 / 40,427 / 41,115 (seed 205) |
| peak GPU memory | 9,620 MiB | 8,376 MiB |
| `bench-cpu` decode, Wick core 12 under load, two runs | 1,078 and 1,069 tok/s | 1,084 and 1,104 tok/s |
| model open | 187 to 323 ms | 61 to 63 ms |

Training is 2.5 to 3% slower and decode 1 to 3% slower. The decode figures were taken on a loaded machine and are about half of claude-505's 2,185 tok/s for the same `sk16` file on its own core; only the ratio is meaningful. `replay_diffs` 0 in all four bench runs.

## Runs
- Pod `vast-64344753`, 2 x RTX 5090, $1.775/h, 04:36Z to 11:23Z, **about $12.0** (ORDER expected $15 to $40; stop line $50). Destroyed and confirmed gone. Binary `543cfdfd…` (6b), cubin `06d1bb3d…`; S binary built from `1c23ccc82`.
- **Config hash (PROTOCOL §3):** `97a72108…` for all four claude-508 reports and for bet 3's `sk16` reports of seeds 20261205 and 20261206, so nothing but the seed and the rows differs (`evidence/closing/config-hash.txt`). It was computed after the runs, not before the scoring, and with `context_rows_state` also removed, which the PROTOCOL's list predates.
- Stage plan identical in X, S and `sk16` of the same seed: 70,333 / 71,328 / 35,008 dialogues; tokens seen 99,660,800 / 99,660,800 / 49,699,840 (49,612,800 at seed 20261205); supervised targets about 99.59M / 99.59M / 32.19M to 32.27M. Seeds 20261205 and 20261206 equal bet 3's `sk16` reports stage by stage; seed 20261128 has no `sk16` report yet.
- Final model sha256: 20261128 `3de23c4dc4be4d5e8078c60e42b36f561ee18785e1e55b4406f72723b9dbad64`; 20261205 `2eb3bc5dc69d473489f7d48188c6bb2b60b10c75c4884a5707da0f9973c89ee5`; 20261206 `e59dc8cf85699825c229ae76854e713172a73662909688fbfb23415dab054e4f`; S `9d1ef1f8f39186ad77402f8677afd3e58c0c2792adaff838c9e21d2f3d83f0fd`. All four, with stage snapshots, reports, logs and five tapes, are kept on Wick under `/mnt/plexpool/uor-r4-archive/c508/` (1.5 G).
- Wall 6,571 / 6,506 / 6,596 s for X, 6,600 s for S. All rc 0.
- Trainer's own dev number (a different framing of DEV-tune, as in claude-506): X 2,034,471 / 2,035,570 / 2,032,863; S 2,215,804; `sk16` 2,245,603 / 2,242,449.
- Free run, 200 prompts, natural end / four-gram loops / cap: X 71 / 167 / 129, 69 / 188 / 131, 52 / 151 / 148; S 42 / 182 / 158; `sk16` 40 / 177 / 160 and 63 / 160 / 137.

## Checks
1. No random draw, nothing else moved: crate test green, shown red once. **Identity with bet 3's build:** the 2M-token run with the flag off gives `a7d15176…` on both the 6a and the 6b binary. `init_sha256_without_context_rows` is equal for X and S at seed 20261128 (`dd8ede54…`).
2. Same rows everywhere: crate tests green; `finite --ctx-negative-chunk-reset` shows 36,740,675 diffs, all in context-row cases, on Wick and on the pod.
3. CPU against CUDA: `finite` 0 diffs on Wick's 4090 and on the pod's 5090, all twelve context-row lines with liveness.
4. Throwaway: second attempt passes (loss 1,110,159 to 382,196, 38.5k tok/s, 227 steps). First attempt: negative 7.
5. Code review: PASS with four low notes (PROTOCOL §10). It did not find negative 7.
6. Float scan: 0 float, 0 division, 0 MMA instructions.
7. Scorer regression: the rebuilt scorer reproduces the stored `z0` tape bit for bit.
- Side arm S: its own parity cases 0 diffs, negative gate fires on every `ctxstate` line and on no plain case, float scan clean (`evidence/s-arm/`).
- Fresh-context review of this REPORT (round 1): FIX on eight points of wording and evidence, all applied; the result tables were checked and stood. Round 2, on the S code and the merge with main: PASS, three low notes left as they are: (i) the S kernel's coordinate draw would not end at a width under 18, and the trainer host does not refuse it (the CPU does; no run used such a width); (ii) the state bit without the rows bit is tested as refused only in the new file form, the old form is refused by the flag mask without a test; (iii) an old-form file with rows and the copy read together would be read as a session-rows file, and no such file exists because the trainer refuses that pair of flags.
- Collision tool: 2 unit tests; it asserts at run time that its window rule gives the model's rows.

## Deviations, disclosed
- **Scoring ran on the pod's CPU, not on Wick** as the PROTOCOL said, to save about ten hours. The scorer is the same source, built on the pod from the PR branch; the status files do not record its commit, so the check is the re-score: the seed-20261128 tape was scored again on Wick with the Wick-built scorer, sha256 `7591f798…`, identical.
- The 6b one-line fix after the PROTOCOL was frozen (above).
- PROTOCOL §8, written before training: the table is 48 optimiser slices on one cursor, the summed input is not clamped at the add, one test path was repointed.
- The S coordinate is taken modulo the width so the small parity shapes can run; at width 1024 it is the PROTOCOL's table (a crate test pins it).
- S's scorer was built from the S branch, because the X scorer cannot read S's flag bit.
- The Wick build's PTX line count differs from claude-485's recorded one; claude-485 recorded no nvcc version, so it is unexplained. The scan passes on both builds.
- **File flag moved at merge time.** The runs wrote the table's flag as block bit 6 (bit 7 for S). While they trained, main gave block bit 6 to claude-511's session rows. At the merge the two flags moved to the header's second flag byte (until now a reserved zero). The four trained files are still read as they are (a file with block bit 6 and no copy read cannot be a session-rows file); a crate test rebuilds that header and reads it. New files are written in the new form, so a re-saved model has a different sha256 from the ones listed above.
- **Build output was committed by mistake and removed before merge.** Commit `e9553eaa1` (the pod-build amendment) also added two cargo `target/` folders (1,157 files, 392 MB) under `collide/` and `trainer/`. I found it while the PR was in the merge queue, took the PR out of the queue, removed the folders from the tree and added `.gitignore` files. The PR is squash-merged, so the files do not reach `main`'s history; they remain in this branch's history until the branch is deleted.
- `c505` controls: two `sk16` tapes read by me with `tally`; `sk64` from bet 3's interim note.
- The reply check's control is `sk16` of seed 20261205, not the same seed as the first X model, and only two of the three X models were run through it.
- The collision tool counts 1,753,997 distinct two-token windows in S250; the ORDER said 1,753,287 (claude-506's count of two-token contexts). I have not traced the 710 difference; the tool's windows include record-start positions, which may be it.

## What I recommend (for the coordinator and the trunk plan; nothing here is started)
The arm is closed by its own rule and I am not proposing a variant of it. The follow-up the plan named for a pass (P4, the 735M rung) is not earned.
One measurement would say which of (a), (b), (c) holds and costs nothing: with the tapes already on Wick, split D2 and D3 by whether a position's window is collided or not, per length. If X matches the two-token table on uncollided two-token windows and loses only on collided ones, the table size is the cause; if X loses equally on both, row capacity or budget is. The ORDER does not name this measurement, so it needs the coordinator's word before I run it.

Evidence: `evidence/` (index in `evidence/closing/README.md`).
