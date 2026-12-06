# claude-511 order — session rows in the model: the copy read picks only from computed candidates [claude]

Parent: `docs/program/TRUNK-SPEC.md` section 2 item 3, criteria C3, C4, C7, C8, C9; plan unit P2. Evidence: claude-510 (anchor recall 1,200/1,200 and 1,199/1,200, value coverage the same, silence 141/150: NOT CLEARED). Casey asked for the plan to be executed (6 Dec 02:51Z); the choice to build this after a census that missed its silence bar was put to him as a card on 6 Dec and **had no answer from him when this was written**. The coordinator (not the owner) said to proceed. The lab proceeds on its own recommendation because every step before a sealed read is reversible and the spend is under the no-wait level; Casey can stop it at any point. Headline: **M2 blind complete correct replies, 21/128 today (claude-484), bar 52/128.**

## Plain statement
The model already has a copy read (claude-459, `butterfly_kvread.rs`): at each step a query is scored against a stored key for **every** earlier position, the top 8 are picked, an integer sparsemax weights them, their tokens vote in the head at both levels, and one trained gate mixes the vote in. Its picks are a trained selection over all positions, and every unit that needed that selection to find a name failed (spec E3). claude-510 showed that a fixed rule finds where to look. This unit changes one thing: **the read scores only the positions of the computed candidate set (at most 32), and picks its top 8 among them.** Weights, votes, gate, loss and backward are the existing code. With no candidates the read picks nothing and the gate has nothing to mix.

That is "compute the address, train only the ranking inside it" (C3). No softmax, no dense layer, no matrix product; the dots are the bounded in-context read dots CHARTER 3.3 allows.

## What is new, exactly
1. **`butterfly_session_rows.rs`** (crate `uor-r4-native-vector`): the claude-510 rule as a streaming state. Repeat event at t: the longest run of 1 to 8 tokens ending at t that ended earlier in the same turn window, p the latest earlier end; surprisal from a table of 4,096 integers (2^20-scaled, from the TRAIN unigram counts, stored in the model file). Anchors: the K = 4 highest-surprisal events at or above θ = 18 bits among events that end inside the **last sentence of the current user turn** (after the most recent sentence-end token); distinct p. Candidates: p+1 … p+8 of each anchor. The set is frozen when the user turn ends, held through the reply, cleared at the next user turn or BOS. Role-marker and sentence-end token ids are configuration, written into the model file.
2. **One selection site changes** in each path: the `select` closure of `kv_forward` (`butterfly_kvread.rs`, the scores over `keys[mem.start..]`) and the top-k loop of the CUDA kernel (`butterfly_kernels_v4.cu`, the loop over `e = ms.start .. ms.n_entries`). With the feature on, they visit only memory entries whose token position is in the candidate set.
3. A trainer flag `--session-rows` and a model-file flag. Off: every hash equals the base trainer's.

## Departures from the spec, stated
- The spec said the copy vote passes "one gate applied once". The existing code mixes at the coarse and the fine level with the same gate. This unit keeps the existing code: claude-494's 0/21 used an **untrained** 13% gate, and a trained gate near 1 on a right pointer loses little by being applied twice. That is an argument, not a measurement; gate (c) below is where it fails if it is wrong.
- The spec's extra hinge on the label "pointed token equals next token" is **not** added. The gate is trained by the ordinary loss through the mix, as in claude-459. One change, not two.
- In a conversation "the question sentence" is the last sentence of the latest user message. claude-510 tested that only where passage and question share one message.

## Arms (PROTOCOL pins every flag before a run)
- **Base** = the recipe and data of the model behind today's headline (claude-483 / claude-484, 21/128 blind): control arm `K`, unchanged, same seed.
- **Arm S** = base plus `--session-rows`. Two seeds. Nothing else differs.
If the base recipe has no copy read switched on, PROTOCOL says so and the control is the base recipe plus the copy read with its original all-position picks; if it cannot be reproduced on a pod within 12 hours per run, stop and report before training.

## Gates before any training result is read
- **G0 parity with the census.** On every A3 validation and A3J item the in-model candidate set at the read time equals the claude-510 tool's set, item for item (2,550 items). Any difference is a stop.
- **G1 identity.** Feature off: CPU digests and the 2M-token trainer hash equal the base build.
- **G2 credit (C4).** A 200-step throwaway: on steps with a non-empty set, the count of query/key coordinates and gate weights with non-zero gradient is reported; zero on all of them is a stop (the NCQ S35 to S46 result repeating).
- **G3 red team.** A fresh-context review of this ORDER before PROTOCOL; a fresh-context code review before the first pod run.

## Pre-read gate (open generators, fresh draws made after the models are frozen and committed; no sealed panel)
For each seed of arm S, replies generated through the ordinary client:
- **(a) Silence, the hard gate.** 300 fresh no-source items: the reply states no value that appears in the passage on at least 286 (95.3%; Wilson lower bound 92.3%). Control K's count is reported beside it.
- **(b) Told value.** 600 fresh A3-wording items and 600 fresh joined-wording items, unseen identities: the reply's value is the asked actor's on at least 71% of each set (spec C8), and above control K by more than the seed spread.
- **(c) The pointer wins the head.** Where the candidate set holds the gold value, the gold token is the model's top token at the value step on at least 71%.
- **(d) Form (C9).** On 100 fresh items the share of replies that start an answer sentence is no lower than control K's.
Both seeds must pass (a) to (d).

## Decision rule (recorded now)
- **Any of (a) to (d) fails on either seed: CLOSED.** No second variant, no retuned θ, K, W, gate or data dose. Sealed panels stay unread. The told-fact read by exact repeats is closed as a line and the M2 rescope goes to the coordinator and the owner.
- **All pass:** the two models are already frozen and committed; the measurement owner reads, once each and in this order, strict-fresh-20261205c (bar 17/24 on the strict set), H2 block 1 (lower bound 80% on real items; no-source rows reported against the same 95.3%), then blind128-20261205. M2 has moved only if the blind count's 95% interval lies above 21/128; the bar stays 52/128.
- A sealed gate fails: closed, panels recorded spent.

## Rivals, stated now
- **Templates.** Every fresh draw comes from the units' own generators. Only the sealed panels and blind128 are other wording.
- **The proposer is on a fourth told-fact read** (claude-454, bet 1, Gate 0 before it). What differs is named above; the kill has no second variant.
- **Silence may be bought by a shut gate.** A gate that never opens passes (a) and fails (b); both are required on the same model.
- **Top 8 of at most 32.** The ranking is trained and was the part with zero gradient in NCQ. G2 looks at it at step 200; (c) at the end.
- **Dose.** The base recipe's told-fact data may teach the reply form without the read (claude-468: 105/128 dev, 0/128 fresh). Control K on the same fresh draws is the guard.

## Scope, cost, stop list
Crate `uor-r4-native-vector` (new module, the one selection site, model-file fields, tests), a trainer copy under this folder with the kernel change, PROTOCOL, evidence, REPORT. Rust only. No binaries or corpora in git. Pod: Vast 4090, at most 3 runs, estimate $10 to $30, cap $50; over that, notice first. Stop: G0 to G2 fail and the fix would change a definition; the base recipe cannot be identified; a pod run exceeds twice its estimate.

## Revision after the red team (6 Dec; binding, and it replaces the text above wherever they differ)
A fresh-context red team returned FIX THEN GO with ten findings. All ten are taken. Its main point: the draft dropped two of the four things the spec said make this different from the closed lines, and left a third closed path switched on.

**Mechanism (replaces "Departures from the spec").** Under `--session-rows`:
1. **The read does not enter the residual.** The read's output gain stays zero and takes no update (`kv_residual_add` is a no-op), so nothing is fed at the input (the claude-454 path, C9).
2. **The vote enters the head once.** Coarse level: the existing mix with the gate g. Fine level: the copy's fine votes are mixed with weight one if g is at least half (16,384 of 32,768) and not at all otherwise. The gate's gradient comes from the coarse level and from the hinge below; a shut gate lets no fine vote through.
3. **The gate has its own local label.** At every position with a non-empty pick set, y = 1 if a picked entry's token equals the next token, else 0. A margin hinge on the gate's pre-clamp value toward 32,768 (y = 1) or 0 (y = 0), added to the gate's weight and bias gradients only. No term at positions with no picks.
So the departures are none; what remains unlike the spec is only that the candidate rule is the claude-510 one (question sentence), which the spec did not yet have.

**Streaming definitions (replaces item 1's window).** A run is a sequence of tokens inside one user message's content; it never crosses a message or role marker. Its earlier occurrence may lie in any earlier user-message content of the conversation, the same message included. An event can hold an anchor only if it ends in the last sentence of the latest user message: after the most recent sentence-end token of that message, where the only sentence-end token is the extractor's `dot_id` (a question mark is not one). On a single-message item this is the claude-510 rule exactly. **Facts told in an earlier turn are in scope and untested by the census**; G0c covers the code path only.

**Gates, added or changed.**
- G0b: for every item of G0, the tokens of the memory entries the read visits equal the tokens at the census candidate positions, on CPU and on CUDA (an entry pairs the key of step t-1 with the token of step t; a set-only comparison would pass an off-by-one).
- G0c: planted two-message conversations (fact in message 1, question in message 2): candidates are the positions after the name in message 1.
- G1b: with the feature on, CPU and CUDA picks are identical on the G0 items.
- G2 uses C4's number: on at least 99% of steps with a non-empty pick set, the gate and the query/key projections receive a non-zero gradient.
- **G4, control first.** Before any training of arm S, frozen control K is scored on its own no-source and form draws (separate from the pre-read draws). K under 293/300 silent is reported and is not a stop for S, but then (a) is read as "S fixes silence", not "S keeps it". PROTOCOL counts the TRAIN no-source items with a non-empty pick set; zero is a stop, since the gate would have no negative of that kind.

**Pre-read gate (replaces (a) to (d)).** Scorer, the value rule (the whole value, free-running reply), the registered no-source reply, the answer-sentence pattern, the generator commits and the draw seeds (derived from the frozen model commit hash) are committed in PROTOCOL before training. The measurement owner draws and scores. (c) uses (b)'s items.
- (a) Silence: the reply is the registered no-source reply and contains no value token on at least **293/300** (Wilson lower bound 95.3%, the bar of C7 and of claude-510; the draft's 286 was weaker and is withdrawn).
- (b) Told value: at least 71% on each set, and each S seed's Wilson lower bound above K's Wilson upper bound on the same items.
- (c) Pointer wins: at least 71% where the set holds gold; K under 71% on the same items; and S under 71% with the vote zeroed at decode.
- (d) Form: on 300 items, S's share of answer-sentence starts is at least K's minus 5 points.

**Sealed reads (replaces the "All pass" bullet).** They wait for the owner's logged answer to the build card; the coordinator's word is not it. Then control K and the pre-named seed 1 of arm S read each panel together, once; seed 2 reads nothing sealed. Order and bars as above; reading stops at the first failed gate. M2 has moved only if the paired S minus K difference on blind128 has a 95% interval that excludes zero; the milestone bar stays 52/128. PROTOCOL states each panel's prior read count; non-zero is a stop.

**Base, settled before PROTOCOL.** Whether the claude-483 / 484 recipe has the copy read on is checked first. Three runs leave no retry: a run lost to infrastructure is rerun once with a notice; a run that completes and fails is not rerun.
