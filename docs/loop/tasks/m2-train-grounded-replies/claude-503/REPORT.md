# claude-503 REPORT — is the name-end separable in the frozen trunk state? [claude]

**Verdict: NOT SEPARABLE, by the registered rule. No causal family meets any of the four clauses on either seed.** Unit 2 as described (train a marking signal at the name-end, re-run the pair read) is therefore not started; the trunk-side pivot is in `PIVOT.md`. Headline (blind M2 complete correct replies) unchanged: 21/128, bar 52/128. No sealed panel was used; H2 block 1 and strict panel c stay sealed and unspent.

## Negatives first
1. **Every causal family fails every clause, both seeds** (`evidence/result.json`, code 2fdff86be, one run). A3 validation, 600 passages, 27 221 positions, 2096 name-ends (2006 of them the last BPE of a multi-BPE name), 4509 non-final name BPE positions. Seed 1 shown; seed 2 differs by at most 6.3 points on any cell (P5's unseen-token recall, 61.8 to 68.0%); P5's recall, precision and first-written-later recall move 2.3 to 3.1 points; everything else moves under 1.5; no sub-condition changes; P4 has no seed.

| family (causal) | recall (bar: lower bound 95%) | precision (bar 90%) | flagged non-final name BPE (bar: at most 10%) | held-out mid-clause recall (bar 90%) | held-out precision (bar 90%) | first-written, opening clause (bar 90%) | first-written, later clause (bar 90%) | unseen final token (bar 80%) |
|---|---|---|---|---|---|---|---|---|
| P1 single frame, perceptron | 1799/2096 (85.8%) | 1799/4816 (37.4%) | 1475/4509 (32.7%) | 159/180 (88.3%, lower 82.8) | 677/1872 (36.2%) | 310/392 (79.1%) | 188/208 (90.4%, lower 85.6) | 649/845 (76.8%) |
| P2 previous and current frame | 1868/2096 (89.1%) | 1868/4426 (42.2%) | 1432/4509 (31.8%) | 173/180 (96.1%, lower 92.2) | 725/1977 (36.7%) | 313/392 (79.8%) | 192/208 (92.3%, lower 87.9) | 673/845 (79.6%, lower 76.8) |
| P4 L1 nearest centroid | 1882/2096 (89.8%) | 1882/9706 (19.4%) | 1377/4509 (30.5%) | 172/180 (95.6%, lower 91.5) | 695/3607 (19.3%) | 306/392 (78.1%) | 191/208 (91.8%, lower 87.3) | 752/845 (89.0%, lower 86.7) |
| P5 L1 5-nearest-neighbour | 1719/2096 (82.0%) | 1719/3579 (48.0%) | 1566/4509 (34.7%) | 145/180 (80.6%) | 637/2124 (30.0%) | 321/392 (81.9%) | 171/208 (82.2%) | 522/845 (61.8%) |

   Sub-conditions that are met in isolation: P2's and P4's held-out mid-clause recall, and P4's unseen-token recall. No whole clause is met by P1, P2 or P5; P4 meets clause 4 only.
2. **Precision is under 51% for every family on every split.** The best causal precision is 50.3% (P5, seed 2). Roughly a third of the positions inside a name that are not its end are called name-ends (30.5 to 34.7%).
3. **Looking one frame ahead does not rescue it** (P3, reported only): recall 1997/2096 (95.3%, lower bound 94.3, still under the bar), precision 46.8%, non-final name BPE flagged 919/4509 (20.4%), and on held-out clause wordings its recall falls to 551/776 (71.0%) and 535/776 (68.9%).
4. **The first-written actor in the passage's opening clause is found less often than later actors and than first-written actors in a later clause, for every causal family** (78.1 to 81.9%), the same place claude-502 lost its training gate.
5. **What this does not show.** These are three simple integer probe families with balanced fits and no tuned threshold, on one generator. A stronger probe, or a threshold moved toward precision, might separate more; that was not tried and, under the one-run rule, will not be tried here. The result is "these registered probes do not find it", which is weaker than "the information is absent".
6. Passages with an exactly right name-end set: 0 to 8 of 600 for causal families (reported, not gated).

## Reading (mine; the counts are in `evidence/result.json`)
- The probes call about a third of name-interior positions name-ends (upper bounds 31.9 to 36.1% against the registered 10%). Name interiors are a large share of the false positives, but the share varies by family, and the rest are ordinary words (P1 seed 1: 1475 of 3017 false positives are name interiors; P2 1432 of 2558; P5 1566 of 1860; P4 1377 of 7824).
- **Hypothesis, not tested here:** a causal state at the last BPE of a multi-BPE name (2006 of 2096 validation name-ends) may be unable to tell that the name is over until the next token. Evidence that this is not the whole story: no A3 name is a BPE prefix of another (census: 0 ambiguous positions), and the lookahead family, which sees the next frame, still flags 20.4% of name interiors and has 46.8% precision, and does not transfer to unseen clause wordings.
- Frame-free baselines for scale: token identity alone gets recall 1251/2096 (59.7%) at precision 44.5% and nothing on unseen final tokens (0/845); clause-opening structure gets recall 73/2096 (3.5%). The frame probes do carry more than token identity (unseen-token recall 61.8 to 89.0%), so the state has a soft "name-like" signal; these probes did not turn it into a boundary.
- Question side (reported): the causal probes find the asked name's end in the question 81 to 93% of the time with 1422 to 2512 false positives over 11 048 question positions.
- Sanity row: fits to labels shuffled within each passage have precision 4.6 to 10.6% against a base rate of 7.7%.

This agrees with claude-501's gate fit (a diagnostic fit on A2, not a registered run: 74 to 90% recall while writing 2.4 to 3.8 times as many positions as there are name-ends) and claude-502's breakdown, now with labels given, non-ternary weights and a nearest-neighbour rule. Three read designs and four registered causal probes did not find a name-end marking on this trunk. That is weaker than showing it is absent (negative 5).

## What ran
- ORDER pre-registered (a8d529190); fresh-context red team "FIX then GO"; fixes applied before any frame was scored (2fdff86be): clause 2 gated on mid-clause names, stratified clause holdout, label-only census with an enforced stop-and-ask, input hashes asserted in code, causally ambiguous name positions skipped and counted, frame-free baselines, passage-exact no longer gated, shuffled-label row demoted to a sanity row.
- Census (`evidence/census.json`, labels and token ids only): no stop condition. Held-out signatures: 7 of 19 name-opening, 2 of 5 mid-clause, 6 of 16 no-fact. Gated group sizes 180, 392, 208, 845. Skipped ambiguous positions: 0 (no A3 name is a BPE prefix of another).
- One `probe1 run` on Wick CPU on the claude-502 A3 frames; the binary asserted rows and frames hashes against the committed claude-502 manifests and recorded them in `result.json`. `probe1` unit tests 6/6 in the cloud container at 2fdff86be.

## Deviations and disclosures
1. The verdict rule changed between the first ORDER (a8d529190) and the run (2fdff86be), after the red team and before any frame was read: passage-exact dropped as a gate in favour of position recall, precision and a name-interior bar; clause 2 narrowed to mid-clause names; the shuffled-label control dropped as a gate because it could not fail. I made those calls; the red team asked for the first two only in part (it asked for a causal ceiling on passage-exact, and I removed the gate instead).
2. Code details the ORDER does not state: fits and the 5-NN reference draw use `splitmix(seed*7919+503)`; 5-NN ties go to the earlier reference, and positive references are stored first; P3 at the last passage position uses the first question frame as its next frame; the role-prefix positions 0 to 3 are never probed; a clause is closed by a DOT or by the question start; when one signature occurs in two strata it takes the lower-numbered one; the question-segment row uses real items only, counted per item (1200), not per distinct passage; items with no fact are dropped before passages are deduplicated; c is the 99th percentile of |u − mu| over all TRAIN frames.
3. The run was launched and committed by the device-side session of this thread (its commit carries its own co-author line). The 15 s wall time and the 6/6 on Wick are its report, not recorded in a file.
4. The branch is stacked on claude-502's (#4546), which was still in CI when this PR opened.
5. I acted on the coordinator's relay (5 Dec 21:52Z), not on Casey's own words.
6. Banned-term grep over the unit folder matches only rule text in the ORDER and in PIVOT.md.
7. `evidence/result.json` was edited once after the run, only to shorten the four input-path keys under `inputs_sha256` (a home directory name was removed); no value changed.
8. Unverified: the two frame-free baselines report the same count of flagged name interiors (667 of 4509). I could not check from the container whether that is a coincidence; neither baseline enters the verdict.

## Decision
NOT SEPARABLE. Per the coordinator's ruling the next step is the trunk-side pivot, written in `PIVOT.md` in this folder as a proposal; choosing among its options is the coordinator's call, and closing slot addressing on this trunk remains the owner's (CHARTER 4.1).
