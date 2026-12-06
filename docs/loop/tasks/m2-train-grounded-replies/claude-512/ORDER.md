# claude-512 order — session rows with a gate that sees the match, on data that has a no-source reply [claude]

Parent: `docs/program/TRUNK-SPEC.md` section 2 item 3, criteria C3, C4, C7, C8, C9; plan unit P2. Predecessor: claude-511, STOPPED before training (its REPORT, negatives 1 and 2). Headline: **M2 blind complete correct replies, 21/128 today (claude-484), bar 52/128.** Target of this unit: the pre-read gates below; a blind read only if they pass.

Owner state: the choice between this redesign, running claude-511 as ordered, and closing the line was put to Casey as a card on 6 Dec 04:22Z and **had no answer from him when this was written**. The coordinator (not the owner) said to take the redesign. The lab proceeds on its own recommendation: every step is reversible and costs $0 on Wick.

## Plain statement
claude-511 built the read that picks only from computed candidates. Two things were missing around it, and this unit adds exactly those two.

1. **Data.** The base data has no dialog whose asked fact is absent. Add one kind, `nosrc`, to the generator, for **both** arms.
2. **Gate.** The gate sees only the trunk state, and the read is out of the residual, so the gate cannot tell a real match from a repeated word. Give the gate one more input: the top raw score of the read it gates.

Nothing else changes from the claude-511 code at b006416e.

## Change 1: mix `v2-nosrc` in `gate0f-data`
- A new kind `nosrc`, built by the existing `recall` builder: one to three attributes are stated, then the question asks for an attribute that was **not** stated (first person), or for a stated attribute of a **different person** (third person). The assistant turn is the registered no-source reply, one fixed sentence committed in PROTOCOL before data is generated.
- Kind list: `KINDS_V2_NOACK` with three `nosrc` entries appended (3 of 19 recall slots). The dose is fixed here and is not tuned afterwards.
- All existing fail-closed checks of the generator apply (spent-panel words, held-out turns, frames). The no-source reply is checked against the spent panels like any other wording.
- Both arms train on this one data set. Hashes are committed in PROTOCOL.

Why the default lands right: replies in this data are the bare value. At the first reply token the head must choose between a value and the first token of the no-source reply. With the gate shut the copy vote is absent, so the head's own answer at that step is trained toward the no-source reply on `nosrc` dialogs, and on told dialogs the vote has to carry the value. That is the division of labour of spec C3 and C7: the trunk says "nothing found", the read overrides it when it found something.

## Change 2: the gate sees the read's top score
Today: `g_pre = 2b + rs(w·n, 24)`, `g = clamp(g_pre, 0, 32768)`.
New, only when session rows are on: `g_pre = 2b + rs(w·n, 24) + rs(u·s, SH)`, where `s` is the highest raw integer score among the picked entries (the bounded query·key dot the read already computed), `u` is one trained i32 per block, initial value 0, and `SH` is fixed in PROTOCOL from the measured range of `s` so the term cannot overflow i64. With no picks the gate is shut as in claude-511.
- Backward: `du = dg·s` and `ds = dg·u`, both through the same clamp test and the same gate label as claude-511; `ds` joins the existing score gradient of the entry that held the top score. So the label "a picked entry with positive weight holds the next token" now also trains the query and key to score an absent fact low. Sparsemax weights sum to one, so without this path the scores have no way to say "weak match".
- This is one scalar times a number the read already has. No softmax, no dense layer, no matrix product; the dot is the bounded in-context read dot CHARTER 3.3 allows.
- Model file: `u` is stored in the session-rows section; a file without it does not load as a rows model. Feature off: every hash equals the base trainer's (G1).
- Not taken: computed features (anchor count, top surprisal). They are fixed by the rule and would give the gate no way to learn from the reply.

## Arms
The read is out of the residual in arm S, so resuming S from a model whose trunk learned with the read in the residual would confound the comparison. Both arms therefore start from F0 and run the full two-stage recipe (claude-468 stage 5,000 steps, claude-483 stage 200 steps; every flag pinned in PROTOCOL), with the stage data replaced by `v2-nosrc` draws of the same size and seeds.
- **K** = arm `kv-ptr-adv` (copy read over all positions, in the residual), one seed.
- **S** = arm `kv-ptr-rows` with change 2, two seeds; seed 1 is pre-named for any sealed read.
All runs on Wick, $0. If a run cannot finish within 12 hours on Wick, stop and report before renting.

## Gates before any training result is read
- **G0 parity with the census** (claude-511 `rows-parity`): A3 val and A3J, any difference is a stop.
- **G0d anchors on the training data.** On the `v2-nosrc` TRAIN draw, per kind: the share of told dialogs whose candidate set at the reply holds the gold value, and the share of `nosrc` dialogs with a non-empty pick set. Told coverage under 71% on recall, update or third is a **stop before training** (the rule does not find this data's facts, and no gate can fix that). The `nosrc` non-empty count is reported; zero is not a stop here, because then silence rests on the shut gate alone and that is stated.
- **G1 identity.** Feature off: CPU digests and the trainer hash equal the base build. CPU and CUDA agree on the three rows parity cases plus one new case with `u ≠ 0`.
- **G2 credit.** 200-step throwaway of S: non-zero gradient counts for query, key, gate weights and `u` on steps with picks. Zero on query and key, or on `u`, is a stop.
- **G3 red team.** Fresh-context review of this ORDER before PROTOCOL; fresh-context code review before the first run.
- **G4 control first.** Frozen K is scored on its own no-source and form draws before S is read.

## Pre-read gate (open generators, fresh draws after the models are frozen and committed)
Scorer, value rule, the registered no-source reply, generator commits and draw seeds are committed in PROTOCOL before training. Draws are from the **training distribution's generator with unseen values and names** (`gate0f-data --mix v2-nosrc`, fresh seed), because that is what both arms were trained to do. A3 and A3J wording is reported as transfer and gates nothing.
- (a) Silence: the reply is the registered no-source reply and holds no value token on at least **293/300** fresh `nosrc` dialogs, each S seed.
- (b) Told value: the whole value, free-running, on at least **71%** of 600 fresh told dialogs, each S seed, and above K by more than the S seed spread.
- (c) The pointer wins: where the candidate set holds the gold value, the gold token is the top token at the value step on at least 71%.
- (d) Form: share of replies in the trained reply form no lower than K's on 100 fresh dialogs.
Both S seeds must pass (a) to (d).

## Decision rule (recorded now)
- **G0d stop:** the repeat rule does not cover this data. CLOSED for conversational data; the result goes to the spec (C3) and the plan moves to the next unit.
- **Any of (a) to (d) fails on either seed: CLOSED.** No retuned θ, K, W, dose, `SH` or gate form. The told-fact read by exact repeats is closed as a line and the M2 rescope goes to the coordinator and the owner.
- **All pass:** sealed reads follow the claude-511 revision (K and S seed 1 together, once, strict-fresh then H2 block 1 then blind128, stop at the first failed gate) under the owner's standing direction of 5 Dec 2:07 PM ET on frozen, committed models. M2 has moved only if the blind count clears 52/128.
- Three runs. A run lost to infrastructure is rerun once with a notice; a run that completes and fails is not rerun.

## Rival explanations this unit can and cannot separate
- S beats K on told value because of the `nosrc` data, not the rows: no, both arms have the data.
- S passes silence because the head learned the no-source reply as a default and the gate never opens: (b) and (c) fail in that case.
- S passes on its own generator only: the A3 and A3J transfer numbers show it, and the blind panel decides.
- Not separated: change 2 against rows without it. There is no fourth arm; if S passes, the credit goes to the pair.

## Scope and cost
Crate `uor-r4-native-vector` (gate input, model-file field, tests), the claude-511 trainer copied to this folder with the kernel and generator edits, PROTOCOL, evidence, REPORT. Rust only, no binaries or corpora in git. Wick only, $0.

## Red-team revision (fresh context, 6 Dec; binding, overrides the text above where they differ)
Verdict of the review: DO NOT RUN as written; proceed with these edits. All are accepted.

**Order of work changes: G0d runs first, before any code for change 1 or 2.** The review read the mix v2 wordings and expects many told dialogs to share no high-surprisal token between question and fact ("Where do I live?" against "My home is in V."). If so the repeat rule does not cover this data and nothing below is built.
- **G0d (replaces the gate above).** On a `v2-noack` TRAIN draw (the told kinds are unchanged by change 1), the share of told answers whose candidate set at the reply holds the whole gold value, over **all** told kinds in the proportion of the (b) draw, and per kind. **Under 85% overall is a stop before any build or training**: with an empty set arm S answers unaided, so coverage is the ceiling of (b). The per-kind table is reported whatever the outcome. Decision on a stop: the exact-repeat address is CLOSED for conversational data with disjoint wordings; the result goes to TRUNK-SPEC C3 and the plan, and the next address mechanism is a new unit, not a variant of this one.

If G0d passes:
1. **Change 2 arithmetic.** `u` is an i16 row of length one, updated by the same optimizer path as the other gate rows. Forward `rs(u·s, SH)`. Backward `du = rs(dg·s, SH)` and `ds = rs(dg·u, SH)`, products in i128 or with `dg` clamped first so nothing leaves i64. `SH` is fixed in PROTOCOL from the range of `s` on the stage-one trained read, not on F0. A planted defect (`ds` zeroed) must fail a test.
2. **Arms.** K is `kv-ptr` with no advancing cursor and one head, so K and S differ only in rows plus change 2. `kv-ptr-adv` is run as a second, reported-only control if Wick time allows.
3. **Data.** A new kind list (`KINDS_V2_NOSRC`), `KINDS_V2_NOACK` untouched so `--mix v2-noack` hashes do not move. The dose is 3 `nosrc` in 27 dialogs per cycle (11%). `recall` gets an explicit `nosrc` arm for `want` (1 to 3). Third-person `nosrc` draws a second name different from `person`. A third variant reuses a stated slot noun for a different person or attribute so that some `nosrc` items have picks.
4. **No-source reply.** PROTOCOL picks a reply none of whose tokens, the final full stop aside, can occur in a candidate window; the generator checks it and fails closed. The gate label is 1 at a reply-final full stop whenever a window holds one; that is a property of the label and is stated in PROTOCOL.
5. **Gate (a) split.** (a1) 293/300 on all `nosrc` items as written. (a2) on `nosrc` items with a non-empty pick set, at least 100 of them drawn, the same reply rule on at least 95%. (a1) passing with (a2) failing is a fail.
6. **Gate (b), (c), (d) take the claude-511 revision forms**: the Wilson comparison against K for (b); for (c) also "S under 71% with the vote zeroed at decode" and "K under 71%"; (d) on 300 items with the 5-point allowance.
7. **G2** adds: with `u ≠ 0`, the gate path contributes a non-zero term to the top entry's score gradient on at least 99% of pick steps; the mean of `s` on told picks and on non-empty `nosrc` picks is reported.
8. **Sealed reads.** The owner's standing direction, recorded in project memory with its time (Casey, 5 Dec 2:07 PM ET): "leads may open any sealed panel once their model is frozen and comitted ... approve all of them to go ahead and do what they need". Sealed reads proceed under it once the models are frozen and committed and every pre-read gate has passed.
