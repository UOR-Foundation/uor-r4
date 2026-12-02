<!-- freshness: sources=docs/labs/one-model-end-to-end/BLOCKERS-2026-11-27.md,docs/labs/one-model-end-to-end/HANDOFF-BACKEND.md,docs/start/where-we-are.md,PLAN.md checked=779cafc7741e36b456739db354a63a43a55c0ca2 -->
# The research journal

One page for the whole research record: every line, what it showed, what it closed, where it stopped,
and what would resume it. It is a synthesis, not a replacement for the records — each row names the
record it comes from, and the rules for reading results are in [how research is done](README.md).

Labels are **proof**, **measurement** or **hypothesis** ([formal vocabulary](../formal_vocabulary.md)).
Line status is one of:

| Status | Meaning |
|---|---|
| **COMPLETE** | A milestone bar was met at its declared scope. |
| **CURRENT** | The line the product path is training or serving now. |
| **POSITIVE** | A measured gain at its scope, with the named controls. |
| **MIXED** | A gain on one metric or condition that does not move the headline number. |
| **NEGATIVE** | The tested configuration failed. It closes that configuration, never the mechanism. |
| **OPEN** | The instrument exists and the comparison has not been run. |
| **BUILT, UNUSED** | The artifact exists and has not been exercised. |

![A research map in four lanes: the discrete path (M1 complete), the float/FBS conversation path (one gate met, replies negative), the matched geometric stack (0.292 bits behind a matched transformer), and the current product line (ternary core at 5.4984 bits, not usable). Each lane names what it settled and what remains open.](../figures/research/lines.svg)

*The four families of work, with their status at the end of 2026-11-28. The sections below give the
evidence for each.*

## The top list

| # | Line | What it showed | Status | Record |
|---|---|---|---|---|
| 1 | M1 discrete model | Predicts the next token better than unigram and T2 on three panels through its integer export; six bars, two seeds | **COMPLETE** | [M1 close](../labs/m1-close-saved-model/README.md) |
| 2 | Human-written text | At batch 64 with twice the text, ahead of T2 at both seeds on 1,460,697 held-out rows; more data did not move it | **POSITIVE**, then flat | [claude-301](../loop/tasks/one-model-end-to-end/claude-301/REPORT.md) |
| 3 | Recall of a told value | 314, 320 and 325 of 578 recall questions at three seeds | **PARTIAL** | [claude-358](../loop/tasks/one-model-end-to-end/claude-358/REPORT.md) |
| 4 | Facts from the state alone | With turn memory dropped, exact replies fall from 377–441 to 171–211 of 2,218: the table supplies the facts | **NEGATIVE** for the vectors alone | [V0, claude-376](../loop/tasks/one-model-end-to-end/claude-376/REPORT.md) |
| 5 | E8 address memory | 188 → 218 and 225 → 254 exact replies of 1,108; half a reply under its bar | **NEGATIVE** at the bar | [claude-346](../loop/tasks/one-model-end-to-end/claude-346/REPORT.md) |
| 6 | Pair experts (from the table) | 137, 135, 134 → 170, 171, 170 good replies of 239 held out | **POSITIVE**, but a stored TRAIN reply | [claude-367](../loop/tasks/one-model-end-to-end/claude-367/REPORT.md) |
| 7 | Pair rows (trained, addressed) | 431 → 527 and 413 → 521 exact replies of 2,218, mostly the turn's own words; the export refuses them | **MIXED** | [claude-370](../loop/tasks/one-model-end-to-end/claude-370/REPORT.md) |
| 8 | FBS conversation reply | Flock-g selects the right fact on 494–504 of 512 questions; answer accuracy 0.023 against a 0.90 bar | **NEGATIVE** at the answer bar | [claude-380](../loop/tasks/one-model-end-to-end/claude-380/REPORT.md) |
| 9 | Causal dyadic (Walsh) mixing | −0.170 bits against its control, recall ×1.9, top-1 +56%, step time 1.7× | **POSITIVE** | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 10 | Cayley–Dickson transport | +0.2 bits against the weighted mixers | **NEGATIVE** | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 11 | Aligned (Voronoi) objective | −0.56 bits at a 2,048-step budget, 3.5× step cost; not a long-budget result | **MIXED** | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 12 | Probe addressing (served readout) | Served top-1 6.0 → 17.2 %, recall 93.1 %, one point off the dense head at 12,288 steps | **POSITIVE** | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 13 | Two-term objective | 0.274 bits behind the matched transformer at full budget; top-1 15.7 → 17.75 % | **POSITIVE** | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 14 | Cosine learning-rate schedule | 4.7028 ± 0.026 bits against linear's 4.7577 ± 0.055 | **POSITIVE** | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 15 | Matched transformer comparator | 4.4106 ± 0.018 against the geometric stack's 4.7028: **0.292 bits** and 1.23× top-1 behind | **MEASURED** benchmark | [record](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md) |
| 16 | Native Q31 state contract | 64 trained steps on CUDA, CPU and CUDA equal after every step, the state replays in the integer crate | **BUILT**; no language claim | [codex-5](../loop/tasks/native-space-state-contract/codex-5/REPORT.md) |
| 17 | Written-state count model | Order-10 reference 1.418136 bits/byte overall, 1.743746 novel; the geometric comparison is open | **OPEN** | [claude-422](../loop/tasks/written-state-count-model/claude-422/REPORT.md) |
| 18 | Backend ternary core | 44.2 M parameters on a 941 M-token reasoning corpus; 5.4984 bits against the sheet core's 5.6238 at 12,288 steps and 256 rivals | **CURRENT**; not usable | [handoff](../labs/one-model-end-to-end/HANDOFF-BACKEND.md) |
| 19 | Integer readout | int8 dot with per-row scales, not a distance; served and dense agree on the sheet path | **CURRENT** | [handoff](../labs/one-model-end-to-end/HANDOFF-BACKEND.md) |
| 20 | Cross-lab M2 panel | 256 rows, 128 opposite-role pairs, no literal or word overlap; sealed off-repo | **BUILT, UNUSED** | [spec](../labs/one-model-end-to-end/crosslab-panel/SPEC.md) |

## The discrete path

**M1 (complete).** A saved discrete model, exported as two seeded `UORLUT01` files, beat the unigram
and T2 count tables on DEV (7,002 / 7,001 of 14,287 against 1,226 and 6,300), on a fresh panel and on
held-out prompt phrasings, through the integer export. It decodes at about 10,900 / 10,600 tokens per
second on an Apple M1. Its limit is reference overlap: 62.5% of the held-out panel's replies occur
verbatim in TRAIN. M1 shows reading new phrasings into known reply kinds, not inventing replies.

**Where it stopped.** The discrete path and the float trunk never joined. The native-state contract
(D85) was meant to replace the float-master-plus-export seam, and only reached a 64-step contract test.

**How to resume.** The discrete path is the only qualified integer model; any claim that the project
serves what it trains should start from it. The open work is joining it to a trunk, not re-closing M1.

## The float (FBS) conversation path

**Human text.** A batch of 64 with twice the text got 331,698 and 342,250 rows right against T2's
256,660 on 1,460,697 held-out rows — the human-text gate. More data did not move the trunk (D4's data
lever was `inside`, so D3 remained the training set).

**Recall and memory.** The models state a told value on 314, 320 and 325 of 578 recall questions.
Dropping the exact turn memory drops exact replies from 377–441 to 171–211 of 2,218, so almost every
fact comes from the memory table, not the vectors.

**Additions tried.** E8 address memory reached 188 → 218 and 225 → 254 of 1,108 and was half a reply
under its bar. Pair experts moved 137 → 170 of 239, but a reply served that way is a stored TRAIN
reply. Pair rows moved 431 → 527 of 2,218, mostly by carrying the turn's own words, and the export
refuses them.

**FBS replies.** Flock-g selected the correct fact on 494–504 of 512 questions and then answered at
0.023 accuracy against a 0.90 bar: selection was solved, use was not.

**Where it stopped.** No FBS configuration produced a useful reply. The line's value now is as a
comparison: it measures what the trunk alone can do, with and without memory.

**How to resume.** The next test is the one recorded for M2: answer in held-out wording with recall
kept, against the no-memory and role-swap controls. The cross-lab panel is built for exactly that.

## The matched geometric stack

This family isolates geometry against a transformer at equal core size, tokens, windows, steps, panel
and metric.

- **Causal dyadic (Walsh) mixing:** positive. −0.170 bits, recall ×1.9, top-1 +56 %, at 1.7× step cost.
- **Cayley–Dickson transport:** negative. +0.2 bits against the weighted mixers.
- **Aligned (Voronoi) objective:** mixed. −0.56 bits at 2,048 steps at 3.5× cost; not shown at budget.
- **Two-term objective:** positive. Recovered the head (top-1 15.7 → 17.75 %) and left the standing at
  0.274 bits.
- **Probe addressing:** closed the served readout. Served top-1 6.0 → 17.2 %, recall 93.1 %, against
  18.1 % dense at 12,288 steps.
- **Cosine schedule:** 4.7028 ± 0.026 against linear's 4.7577 ± 0.055, and the standing moved to
  **0.292 bits** behind the matched transformer (4.4106 ± 0.018).

**What this family established.** The geometric stack is now *served as well as it is trained*, so the
deployment no longer hides a second deficit; what remains is model quality. The arc was 1.71 bits
behind → 0.292, from lifting a rival-count kernel cap, a learning-rate sweep, the two-term objective,
probe addressing and the cosine schedule.

**Where it stopped.** At 0.292 bits and 1.23× top-1 behind a transformer of the same core size, and
the line has not gone past 12,288 steps at this budget.

**How to resume.** The remaining gap is ranking quality, not serving. The untested levers in the record
are the head/tail decomposition at longer budgets and the schedule/curriculum interaction. Any longer
run has to answer the degradation below first.

## The current product line

**Corpus.** A 941 M-token reasoning corpus: 433,402 rows, 95 % of the donor's generated tokens kept
against 31 % for the answers-only corpus, with a pinned tokenizer.

**Model.** A 44.2 M-parameter dense ternary core (37.9 M ternary; width 768, dense feed-forward 4,096),
256 rivals, int8 dot readout with per-row scales.

**Result.** 5.4984 bits against the 86k sheet core's 5.6238 at 12,288 steps and 256 rivals, top-1
349 / 2,033 against 330. At matched rivals and steps the dense core is the better backend.

**Two measured limits.** Bits rise after about 4,096 steps under both cores and at both rival counts
(sheet 5.4745 → 5.5002 → 5.6238; dense 5.5231 → 5.4015 → 5.4984) while top-1 keeps improving, so the
head sharpens while the tail spreads; the record leaves the tail-weight question open. The mask covers
reasoning as well as the answer, so the model emits reasoning first, and a reply-capped scorer needs
the answer-only variant.

**Where it stopped.** The 44 M model has not been trained to a usable state, and the float-safetensors
checkpoint meets the discrete snapshot conversion at the seam between the tracks.

**How to resume.** First resolve the degradation; then a longer run at 256 rivals. The integer serving
path for the ternary core is the missing piece that makes "trained = served" true for this line.

## The benchmark and the long route

- **Written-state count model (open).** On the sealed D87 test the order-10 reference measured
  1.418136 bits/byte overall and 1.743746 novel. To pass, the geometric model must reach at most
  1.134508 overall and 1.394996 novel — 80 % of the reference. That comparison has not been run.
- **Native Q31 state (built).** A shared integer state that training and serving both hold, with
  bit-identical replay, is the long-term route (D85). It has a 64-step contract test, not a model.

## How the mechanisms tie together

| Transformer part | Mechanism | Board status | Where it is used |
|---|---|---|---|
| Token embedding | Prime-zeta codebook, address cells | ACTIVE | M1, FBS |
| Which earlier tokens matter | Route, Flock and Relation reads | ACTIVE; effects not isolated | M1 (Flock), FBS |
| Feed-forward (most of the multiply) | Hamilton rotation gate, SpiralCore/FBS routes, **dense ternary core** | ACTIVE; the ternary core is **not yet a board row** | M1/FBS; backend line |
| Output and loss | Admission and rank-margin hinge; **int8 dot readout** | ACTIVE; int8 readout not yet a board row | M1; backend line |
| Learning | Discrete learning; gradient training | ACTIVE | M1; FBS and backend |
| Serving | D11 integer tables; int8 dot | ACTIVE | M1 and FBS artifacts; backend readout |
| Memory | Exact addressed memory, E8 orbit, object store, pointer key | ACTIVE / mixed by line | FBS additions; M3 open |
| Training-serving seam | Native Q31 state contract (D85) | BUILT | Contract test only |

Two things tie the families together. First, the **served readout is no longer the problem** on the
sheet path: probe addressing brought served within one point of dense at 93 % recall. Second, the
**comparison that matters is the count model**, not the transformer: D87's reference is a hard floor,
and no geometric model has been scored against it.

## Where we left it, and why

1. **The degradation is unresolved.** Bits turn upward after about 4,096 steps under both cores. Until
   it is explained, every longer run spends compute against a moving target. This is the first thing to
   fix, and it was the reason the epoch was left paused.
2. **The count-model comparison has not been run.** The geometric model's honest capability bar is
   1.134508 / 1.394996 on D87. Until it is measured, "better than a transformer" is not the question
   that decides whether the approach works.
3. **The product line is not trained to a usable state.** 5.4984 bits is the best measured backend
   result, not a usable model, and the ternary core has no integer serving path yet.
4. **The M2 panel is built and unused.** It waits on a model that clears the fresh panel first.
5. **GPU work is paused** under the owner's D94 freeze: no new jobs on Wick or pods until it lifts.
   That is a decision, not a result.

## A more correct track, if one exists

These are hypotheses, in the order the record supports. None is claimed as a result.

1. **Make the count-model floor the gate.** Score the geometric model on D87 against 1.134508 /
   1.394996. If it cannot beat a count model at equal bytes, no amount of transformer comparison
   matters; if it can, that is the first honest capability result since M1.
2. **Decompose the degradation before any long run.** Measure head and tail separately at 4,096, 8,192
   and 12,288 steps, with the LR schedule held fixed, then vary one lever at a time. The cosine result
   (0.055 bits, twice its own spread) says the schedule interacts with the endpoint; the tail weight is
   the recorded open question.
3. **Keep the served path fixed while measuring quality.** Probe addressing already closed it on the
   sheet core (93.1 % recall, 17.2 % served vs 18.1 % dense). Changing both at once is how the earlier
   1.76-bit "gap" became a confounded comparison.
4. **Build the ternary core's integer serving path.** Until `uor-r4-integer` can evaluate the dense
   ternary MLP, the served model is not the trained one, and the integer claim is incomplete.
5. **Treat the int8 dense core as an instrument question.** It trained to zero top-1 and zero recall.
   That is a numerical-gradient check before it is a mechanism judgement; the record does not yet
   classify it.
6. **Use the M2 panel with its controls.** `no_memory` and `role_swap` are what separate a grounded
   reply from a positional one; the panel is sealed and ready.
7. **Data before capacity.** The reasoning corpus kept 95 % of generated tokens; the answer-only variant
   exists for reply-capped scoring. The next data question is quality on held-out human text, not more
   of the same donor.
8. **Keep the native-state route in view.** D85 is the only route that removes the export seam by
   construction; it has a contract test, not a model, and it should be judged on that.

## Sources

- [Measurement record, 27–28 November](../labs/one-model-end-to-end/BLOCKERS-2026-11-27.md)
- [Backend handoff: corpus, data root, checkpoint, measured configuration](../labs/one-model-end-to-end/HANDOFF-BACKEND.md)
- [Where UOR-R4 is today](../start/where-we-are.md) and [where it is going](../start/where-were-going.md)
- [Cross-lab M2 panel spec](../labs/one-model-end-to-end/crosslab-panel/SPEC.md)
- [Mechanism board](../mechanisms/README.md), [open questions](open-questions.md), [findings](findings.md)
- [The plan](../../PLAN.md)
