# claude-495 report: bet 4 Step 0, explicit slot addressing [claude]

Headline served: M2 blind complete correct replies, bar 52/128, best read 21/128. **This report moves no headline number and is not evidence about the bar.** Hardware (D84): CPU only, a cloud container with 4 vCPUs (Intel Xeon @ 2.30GHz); trainer about 6 seconds per seed.

## Negatives and limits first
1. **The PASS is a precondition check and is reachable by construction.** Token type comes from the codebook block layout, clauses are cut by DOT, name codes are fixed hashes and the payload is the value code. What was learned is about 64 mask entries, about 40 cue/filler embeddings and one threshold. The red team said so before the run and the ORDER says so; nothing here counts toward the portfolio.
2. **Generator B could not differ much from A in what the model can see.** The state is a sum over a clause, so word order inside a clause is invisible; B differs in cue subsets, filler, entity counts, distractors and clause order, all of which the sum handles. A-heldout and B score the same (below). B tests identities and variation, not syntax.
3. **Fallback B author, not a lab.** antigravity and deepseek did not reply in the window. B was built by a fresh-context subagent from CONTRACT.md alone (substitution recorded in `docs/program/panels.md`). Its side fields use raw ids, which my parser had to convert (fixed before any read, models unchanged). One panel, one author.
4. **Replication is weak:** both seeds share the codebook and differ only in init and passage stream. The hand lookup with all-ones masks and the trained cues scored 91.5% (seed 1) and 10.3% (seed 2): the learned masks are doing real work, but the solution is not unique.
5. **No GPU, no real text, no output head.** How the read reaches a token is deferred to bet 1's single-gate head (ORDER item 5). Deterministic on CPU only; GPU/M1 parity is owed before Step 1 (D85).
6. **Disclosed deviations found in review.** (a) The training loss for real elections adds `max(0, d_gold - 32)` for a gold slot far from the query; the ORDER's rule was a flat reject-miss of 8 above tau_train = 40. TRAIN only, nothing held out is touched, and no retune followed. (b) Candidate moves are drawn with replacement and ties go to the first sampled, not to the fixed order the ORDER names. (c) The G1 untrained baseline picks its tau from TRAIN like the model, and for an untrained model the best tau rejects everything, so its 0/400 selection and 99 to 100/100 no-source are the all-reject point, not evidence that untrained keys select badly; "model lower bound above G1 upper bound" is met trivially. (d) The shuffled-key control rotates the stored keys by one slot instead of a seeded permutation: it is a construction check (a correct model must fall to about 0), not evidence. (e) Exchanged-answer is 389/389 because 11 real elections have no same-role different-value rival and are skipped. (f) The gated row that carries evidence is selection against G2 (the role-blind name lookup, 200/400) and the no-source controls.
7. Blocks 2 to 4 were not opened (the band rule did not fire).

## Result on sealed panel B, block 1 (n = 400 real, 100 + 100 no-source), frozen seeds 1 and 2
Wilson 95% bounds in %. Frozen before B existed (`evidence/seed*/frozen.json`); tau 37 and 35 chosen from TRAIN only.

| Measure | Seed 1 | Seed 2 | Needed |
|---|---|---|---|
| Selection, all real | 400/400, lower 99.04 | 400/400, lower 99.04 | lower ≥ 80 |
| Fact order 0 / 1 (point) | 100 / 100 | 100 / 100 | ≥ 80 each |
| Answer decode from payload | 400/400 | 400/400 | reported |
| No-source a / b select nothing | 100/100, lower 96.30 each | 100/100, lower 96.30 each | lower ≥ 80 |
| G1 untrained init, selection | 0/400, upper 0.95 | 0/400, upper 0.95 | model lower > upper |
| G2 role-blind name lookup | 200/400, upper 54.87 | 200/400, upper 54.87 | model lower > upper |
| Shuffled-key control | 0/400, upper 0.95 | 0/400, upper 0.95 | upper < 2 x chance = 28.98 |
| Exchanged-answer flip (construction check) | 389/389 | 389/389 | ≥ 95% |
| Hash baseline, fields (reported only) | 316/400 = 79.0 | same | not gated |
| Oracle ceiling, fields | 400/400 | same | reported |
| Chance (mean 1/n_written) | 14.49 | 14.49 | reported |

All 400 real elections right means every variation family scores 100% (families: shared-value and shared-other-role distractors, filler between and inside, wide cast, adjacent and far pair, question variants, single-cue mix; no-source families 100/100 each). A-heldout (not gating): 400/400 real, 200/200 no-source in both seeds.

**Verdict by the frozen table: PASS in both seeds on block 1** (every row meets its threshold). Determinism: training both seeds a second time reproduced `frozen.json` parameters hash and both score files byte for byte. Direction lock: the forbidden-term grep over `slot0` is empty and the float ratchet reports no added sites.

## What this does and does not say
Integer counterfactual moves train writer and question key masks plus cue alignment to a working nearest-key slot read, with a TRAIN-frozen reject threshold, on fresh identities and cue/filler variation, from tokens alone. It says nothing about text, pretrained trunks, hidden-state keys, or the blind bar. Step 1 is a separate ORDER: it must replace the hand-set type layout with keys from a trunk's state, specify the decode, take bet 1's gate, and clear a FIT sheet (CHARTER 4.5) before any claim on 52/128.
