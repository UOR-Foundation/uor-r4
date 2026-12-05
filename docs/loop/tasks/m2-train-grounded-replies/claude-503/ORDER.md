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
- **Balanced fits**: name-ends are a minority of positions; the perceptron alternates classes and the neighbour vote uses equal reference counts, which favours recall over precision. Registered as is.
- **Skipped positions**: a name BPE position is skipped in every fit and metric when the name tokens alone cannot decide it: a name-end whose BPE sequence is a proper prefix of another name, or a non-final position whose sequence so far is another full name (names from TRAIN and validation labels). Counts are in the census.
- **Standard split**: fit on all TRAIN positions, test on all validation positions.
- **Clause holdout**: each passage clause gets a signature = its token ids with name spans and value tokens removed, and a stratum: the name opens the clause, the name comes later in the clause, or no fact. In each stratum a third of the signatures (rounded up), those with the lowest `splitmix(sig ^ salt)`, are held out. Fit on TRAIN positions in kept clauses only; test on validation positions in held-out clauses only. Because a frame is causal, a name that opens its clause has not seen the clause's wording, so **only names that come later in a held-out clause test unseen wording**; the gate uses that group.
- **Census first** (`probe1 census`, labels and token ids only, no frame): sizes of every gated group, signature counts, skipped positions. **Stop-and-ask before any frame is scored** if fewer than 2 mid-clause or fewer than 4 fact signatures are held out, or any gated validation group has under 100 positions.
- **Inputs**: `probe1 run` refuses to start unless the rows and frames hashes equal the committed claude-502 manifests, and records them.
- **Baselines that read no frame**, same metrics: token identity (positive iff the token id was a name-end token in TRAIN); clause-opening structure (positive iff the position opens a clause and its token never opened a no-fact clause in TRAIN).
- **Reported, not gated**: later-actor recall; multi-BPE name-end recall; passages with an exactly right name-end set; question segment (recall of the asked name's end, false positives); a fit to labels shuffled within each passage (it cannot pass by construction; reported as a sanity row only); every family on both splits.

## Verdict (seeds 1 and 2; integer Wilson 95% bounds)
**SEPARABLE** iff one causal family (P1, P2, P4 or P5; the same family on both seeds) meets all of:
1. standard split: position recall lower bound at least 95%, precision lower bound at least 90%, and false positives on non-final name BPE with upper bound at most 10%;
2. clause holdout: recall on mid-clause name-ends in held-out clauses, lower bound at least 90% (at least 100 positions), and precision over all held-out-clause positions, lower bound at least 90%;
3. standard split: recall on the first-written actor's name-end, lower bound at least 90% in **each** of two groups (the name is in the passage's opening clause; another clause comes first), at least 100 positions each;
4. standard split: recall on validation name-ends whose final token id was never a name-end token in TRAIN, lower bound at least 80%, at least 100 positions.

**Anything else is NOT SEPARABLE.** One run, no variant, no rerun, no added family. Passage-exact is reported but not gated: with 30 to 60 positions per passage it measures passage length as much as the state. Four causal families are tried against one bar; I do not correct for that and will say so beside any pass. A pass on clause 4 can still be a proper-noun token property carried into the state rather than a "name has ended" state; the multi-BPE and non-final rows are there to tell those apart, and the REPORT must read them.

## Compute
Wick CPU, 4 idle cores (not 28 to 31), nice 10, one process, minutes. No GPU, no pod, no trunk change.

## Deliverables and conduct
ORDER, `probe1/` with unit tests (planted signal passes while the frame-free baselines do not, no signal fails, stratified disjoint holdout, ambiguity flags, verdict rule), one fresh-context red-team pass before the run (done 5 Dec ~22:00Z: FIX then GO; its four blocking points and the others are applied in this revision: gate 2 moved to mid-clause names, stratified holdout with an enforced stop-and-ask, causal ambiguity skipped and counted by a label-only census, input hashes asserted, the shuffled-label row demoted to a sanity row, structure baseline and multi-BPE rows added, passage-exact no longer gated), `evidence/census.json` and `evidence/result.json` with the code commit, REPORT negatives first, own fresh-context review, merge queue. Nothing under `crates/`; no binaries or frames in git; banned-term grep over the unit folder empty except this file's rule text. Every deviation disclosed.

## Stop-and-ask (to the coordinator)
The A3 frames on Wick do not match the claude-502 manifests; the census says stop; a result needs a mechanism this ORDER does not name.
