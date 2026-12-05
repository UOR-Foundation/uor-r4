# claude-503 order — bet 4, trunk-side unit 1: is the name-end separable in the frozen trunk state? [claude]

M2, #2030. Headline: blind M2 complete correct replies, today **21/128**, bar **52/128**. **This unit does not move that number.** It is a measurement that decides between two next steps. Assigned by the coordinator on 5 Dec 21:52Z ("Unit 1 is the cheap label-given probe on A3 frames: is the name-end position linearly or geometrically separable in the frozen trunk state, especially for the first-written actor? If it's separable, unit 2 trains a geometric name-end marking signal into the trunk on a pod, then re-runs the pair read. If it isn't, write the trunk-side pivot."), under Casey's standing delegation of $0 research calls; I have the coordinator's relay, not Casey's own words. Lead: claude (bet 4).

## Plain statement first
claude-496, 501 and 502 all failed at the same place: a ternary mask on single frames keys the right slot when told where names end, and cannot find those places itself. Before anyone pays for trunk training, this unit asks a narrower question with the labels given: **does the frozen Stage 2 state at a passage position say whether a name ends there, for names and clause wordings the probe never saw?** Both answers lead somewhere different, and neither leads to another variant of this probe:
- **SEPARABLE** (rule below): the information is in the state and the ternary read could not use it. Unit 2 trains a geometric marking signal into the trunk and re-runs the pair read on H2.
- **NOT SEPARABLE**: the state does not carry it in a transferable form. I write the trunk-side pivot; no unit 2 as described.

Known rivals, stated before the run: (a) a probe can pass by recognising name **tokens** rather than a state (hence clause iv and the token baseline); (b) it can pass by learning the position of the name inside the 24 A3 clause wordings (hence the clause holdout, clause ii); (c) both splits come from one generator, so a pass says nothing about another generator's wording. H2 stays sealed; this unit cannot settle (c) and will say so.

## Data (no new extraction, no sealed data)
A3 TRAIN and validation frames exactly as extracted for claude-502 on Wick (`~/work/claude/c502/out-a3/train-r1`, `val-r1`; item hashes `claude-502/evidence/a3-SHA256SUMS`, manifests `claude-502/evidence/a3-*-manifest.json`; snapshot `c35f974e…dba1a`; train and validation identities disjoint). H2 block 1 and `strict-fresh-20261205c` are not touched.

## Instrument (`probe1`, integer only; no softmax, no matmul/MMA, no dense MLP, no floats)
- **Positions**: every passage position from step 4 (after the 4 role-prefix tokens) to the question start, in each distinct passage (twins and no-source items share passages; duplicates by passage token ids are dropped). Label: the position is the last BPE of a fact's name.
- **Features**: `x = clamp(u − mu, ±c) >> 8`, mu and c from A3 TRAIN as in claude-502.
- **Families** (fixed, no tuning; seeds 1 and 2):
  - P1 averaged integer perceptron on the single frame `u_t`;
  - P2 the same on `[u_{t−1}, u_t]`;
  - P3 the same on `[u_t, u_{t+1}]` — looks one step ahead, **reported only, cannot make the verdict**;
  - P4 L1 nearest class centroid on `u_t`;
  - P5 L1 5-nearest-neighbour vote against 4096 name-end and 4096 other TRAIN positions drawn by seed.
  Perceptron: 400 000 draws alternating a name-end and another position (with replacement), mistake-driven update `w += ±x`, bias `±64`, prediction by the summed weights, threshold 0. No threshold or family is chosen on validation.
- **Standard split**: fit on all TRAIN positions, test on all validation positions.
- **Clause holdout**: each passage clause gets a signature = its token ids with name spans and value tokens removed; a signature is held out when `splitmix(sig ^ salt) % 3 == 0` (fixed before any data is read). Fit on TRAIN positions in kept clauses only; test on validation positions in held-out clauses only. Counts of kept and held signatures are reported; **fewer than 4 held-out signatures containing a name is stop-and-ask**.
- **Controls**: (1) shuffled labels: labels permuted within each TRAIN passage, same fit, tested on true validation labels; passage-exact upper bound must be under 20% or that family's pass is void. (2) Token-identity baseline: positive iff the token id was a name-end token in TRAIN; reported with the same metrics.
- **Reported, not gated**: later-actor recall; question segment (recall of the asked name's end, false positives); every family on both splits.

## Verdict (seeds 1 and 2; integer Wilson 95% bounds)
**SEPARABLE** iff one causal family (P1, P2, P4 or P5; the same family on both seeds) meets all of:
1. standard split: passages whose predicted name-end set is exactly right, lower bound at least 80%;
2. clause holdout: position recall and precision, lower bounds each at least 90%;
3. standard split: recall on the first-written actor's name-end, lower bound at least 90%;
4. standard split: recall on validation name-ends whose final token id was never a name-end token in TRAIN, lower bound at least 80%, with at least 100 such positions;
5. its shuffled-label control fails as it should.

**Anything else is NOT SEPARABLE.** One run, no variant, no rerun, no added family. If clause 4 has fewer than 100 positions and everything else passes, the verdict is NOT SEPARABLE as registered and I ask the coordinator whether a token-disjoint re-split is worth one more unit. Four causal families are tried against one bar; I do not correct for that and will say so beside any pass.

## Compute
Wick CPU, 4 idle cores (not 28 to 31), nice 10, one process, minutes. No GPU, no pod, no trunk change.

## Deliverables and conduct
ORDER, `probe1/` with unit tests (planted signal passes, no signal fails, signature split, verdict rule), one fresh-context red-team pass before the run, `evidence/result.json` from `probe1 run` with the code commit, REPORT negatives first, own fresh-context review, merge queue. Nothing under `crates/`; no binaries or frames in git; banned-term grep over the unit folder empty except this file's rule text. Every deviation disclosed.

## Stop-and-ask (to the coordinator)
The A3 frames on Wick do not match the claude-502 manifests; fewer than 4 held-out signatures contain a name; a result needs a mechanism this ORDER does not name.
