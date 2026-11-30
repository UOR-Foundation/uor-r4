# Order: a conversation look-back read for `UORBFY04`, one GPU run of two arms (`claude-454`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #176 and #24.

- **Prior unit:** `claude-448` (PR `#198`, `f0ff075e87fbdaa4e521bbd98994266070b94247`). Six `D=1024` arms, `0` of `256` told-fact replies on every finished arm. The arm with no fix, `f0`, has the lowest losses.
- **Milestone:** M2 headline, complete correct replies on one saved model. The gate here is the reply count on `m2-fresh256` and replies read through the ordinary client. Loss numbers are instruments.
- **Charter:** §3.1 to §3.7 and D85. Integer `i16` Q15 only, no softmax or squashing, no CUDA `/` or `%`, `dev-test.*` never opened. §3.3 is open for this model family: see "Open rule question" below.

## Owner approval

- **What the owner was shown** (in the [claude] chat, `2026-11-30T02:42:23Z`): saved `f0` replies through the ordinary client; pairs of conversations that differ `58` or `30` tokens before the reply and get the same `48` reply tokens; five rival explanations; the test below with its three bars; what a pass and a fail each lead to. [claude] asked, verbatim: "Run the look-back test as laid out — yes, or not yet?"
- **Owner's answer, verbatim** (`2026-11-30T02:45:19Z`): "Yes, run it".
- **Owner's words on compute, verbatim:** "you may rent vast gpu's if you need as much as you need to complete this work" and, on Vast credit (`2026-11-29T03:16:52Z`), "it refills at 20 so go ahead and just run it you muppet".
- **The owner's instruction this unit is run under, verbatim:** "Own the decision about what is broken. Before spending compute, show me the actual conversation, the competing explanations, and which result would make you abandon your preferred explanation. Afterward, show me what the saved model says through the ordinary client and what it could do before that it lost. If both outcomes lead you to recommend another variation of the same test, stop and explain what you still don't understand."
- **What the owner was not asked.** Public hosting or a Studio listing of any Butterfly file; any change to a milestone field; a ruling on §3.3. None is taken from "Yes, run it".
- **One figure [claude] gave the owner was wrong.** The message said the true-over-shuffled gain is "today 3,927". The saved `250M`-token model gives `3,972` (95% interval `2,939` to `4,952`); the saved full-`TRAIN` `f0` gives `8,726` (`7,291` to `10,245`). Both are far below the bar of `50,000`, and the bar is unchanged.
- **Second approval: told-fact training in both arms** (Amendment 5). In the chat of a second [claude] session the owner was shown why every `claude-448` arm failed, four rival explanations, three outcomes and a cost, and was asked, verbatim (`2026-11-30T04:18:02Z`): "Should I add told-fact training to both arms of the look-back run before it starts: "Yes, add it" or "No, run as approved"?"
- **Owner's answer, verbatim** (`2026-11-30T04:19:01.594Z`): "Yes, add it".
- **Two things the owner was told with that question were wrong.** Verbatim: "this changes PR 241's run, which hasn't started" and "none extra. It stays one pod and two arms" (on cost). The run had started at `2026-11-30T04:16:31Z`. The lab's reading, not the owner's words: the yes is to the content of the approved two-arm run, so the started run is replaced by the same two arms with the slice; the extra cost is named in Amendment 5.
- **Owner decision D94** (not given in this session's chat; read from `docs/integration/DECISIONS.md` on `main` at `fcdda191ab45e3e78e66dd8a98ef8ff2adf67f4d`). Asked whether the D94 hold stops this unit's pod, the owner answered, verbatim: "Let it finish (Recommended)". The lab's reading, not the owner's words: this pod finishes its two-arm run, nothing is rented after it, and no full-size build starts until Gate 0 passes.
- **One branch [claude] gave the owner no longer exists.** The message said a fail would "return to the reader line". At `2026-11-30T03:03:39Z` the owner said "Drop the reader line" (D92). The lab's reading, not the owner's words: a fail now ends in a stop and an account of what [claude] does not understand, with no next model line named.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_lookback.rs`
- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `crates/uor-r4-native-vector/src/lib.rs`
- `docs/loop/tasks/end-to-end-integration/claude-454/**`
- `docs/roadmap/items/end-to-end-integration.md`
- `docs/research/notebook/m4-serving.md`

## Plan

1. **Mechanism.** At each token the read finds the longest ending of the conversation so far (`4`, `3` or `2` tokens) that also occurred earlier, takes its latest earlier occurrence, and returns the token that followed it there. It is an exact integer lookup with no learned state. The model gets one learned vector for that token and matched length, added to the token's own vector before the first layer. The table starts at zero, so an untrained look-back model computes exactly what the model without it computes.
2. **Native space (D85).**
   - Schema: `UORBFY04 v1` `i16` Q15 weights plus one table of `3 x vocab x dim` `i16` Q15 values, written after the layers. One header byte that was reserved as zero marks its presence: a file without the table has the same bytes as before, and old readers refuse the new byte. The session state gains the conversation's token history and three exact maps from an ending to where it was last followed.
   - Shared operators: one read (`ConversationLookback::observe`) used by the trainer's row builder, the evaluators and the serving session; one add in the reference step, the prepared fast path and the CUDA training and evaluation kernels.
   - Replay oracle: GPU-against-CPU finite parity on `40` runs (`20` with the table), `0` diffs, with two negative gates (training kernel without the table's gradient; evaluation kernel without the add) that each turn the gate red on the table's runs only. Prepared-against-reference `0` diffs. After training, the cold reload and the CUDA-against-CPU replay fixture.
   - Gradient and update: the gradient that reaches the token's own vector is also written to the read's row. The table is the last slice of the flat AdamW state; nothing before it moves.
   - Serialization: lossless `to_bytes` and `from_bytes`, no numeric conversion.
3. **Free count first (done before this order's GPU step).** On all `2,670` `dev-tune` records, how often the read from the prompt names the right next reply token where saved `f0` picks wrong. Bar `20` per thousand reply tokens.
4. **Host check.** A toy conversation with a fact `40` tokens back, trained with and without the read on the CPU and scored through the serving session. It tells a wiring fault from a model that does not learn to use the read. It claims nothing else.
5. **Run.** Two arms on one Vast `2 x RTX 5090` pod, same seed, data and schedule as the saved `250M`-token model (`200M` + `50M` SFT): the control with no table, and the same shape with the table. `SHEET.md` with a non-author FIT comes first.
6. **Read-out, in this order.** Told-fact replies on `m2-fresh256` with its two controls; the `58`- and `30`-token conversation pairs through the ordinary client; conversations whose words are in no panel, typed through the same client; then the true-over-shuffled gain and the losses.
7. **Afterward, for the owner.** The same `15` conversations as the saved baseline (Wick `~/work/claude/c453/baseline-20261130/`), old reply beside new, and what the new model lost: reply loss, tokens per second on one M1 core, bytes on disk, exact GPU-against-CPU replay, replies that end by themselves.

## Bars, fixed before the run

1. The look-back arm's true-over-shuffled gain on `dev-tune` first answers is at least `50,000` micro-BPB.
2. The `58`-token pair and the `30`-token pair each get replies that differ within `48` tokens through the ordinary client.
3. Told-fact replies on `m2-fresh256` are above `0` of `256` while the no-memory control stays at `0`.

- **Pass (all three, and at least one off-panel conversation answered with its told value):** no further test. The full-size model is trained with the look-back once and put forward for the Studio; a public listing still needs the owner's word.
- **Anything else:** [claude] proposes no further memory, band or wider-window variant, shows the replies, and says what it does not understand.

## Open rule question

- `claude-448` ORDER Amendment 4: the V4 head (`block_head_dots_64`) and its memory route (`block_pkm_head_route`) are hand-written dense loops, and whether they break CHARTER §3.3 is the owner's to rule. That amendment closed further V4 fits until a ruling or a replacement of both loops.
- The owner was told of the finding in chat on 29 Nov (`19:16` UTC) and has not ruled. The lab's reading, not the owner's words: "Yes, run it" releases this one run of this one test with the head as it is; it is not a ruling on §3.3.
- Every result of this unit is therefore **diagnostic only**: no milestone, Gate 1 qualification or `DEV-test` read rests on it. A full-size model that follows a pass is not called a milestone model with these loops in it.
- **Answered by D94 (`2026-11-30`), after the first launch.** The owner amended CHARTER §3.3, owner's words: "Bounded integer dot products are permitted in routing, dynamic in-context associative/KV reads, and hierarchical output heads (including `block_head_dots_64`, `block_pkm_head_route`, and dynamic in-context KV reads)." Both loops are permitted by name. The lab's reading, not the owner's words: this unit's results stay diagnostic for a different reason, which is that the owner was asked for one test run and no milestone field was put to the owner.

## Done-Check

- Library and trainer tests pass; the parity gate passes at `0` diffs with both negative gates red; `SHEET.md` carries a non-author `TEST FITNESS: FIT`; the run is classified under the sheet; `REPORT.md` puts negatives first and shows replies in words; `uor-harness loop pr-check --pr <N>` PASS; fresh-context exact-head review; merged and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** stop before the GPU run if the free count is under its bar, if the parity gate has any diff, or if a file without the table changes any byte or any output.
- **Stop list:** never open or copy `dev-test.*`; no float, squashing or CUDA `/`; never touch another session's GPU job, lease or files; never write into a sealed run folder; the Hugging Face token never goes to Wick or a pod log.
- **Not in this unit:** a full-size run; a replacement for the two dense loops; any Studio listing; any reader work (D92).

## Amendments

1. **Batch `170`, not `192`** (`2026-11-30`, before the run). Plan step 5 says "same ... schedule as the saved `250M`-token model", which trained at batch `192`. Both arms train at batch `170`: `18,090` tokens/s against `10,875` on an RTX 5090, measured in `claude-448`. The comparison is `lb` against `c0` of this run. The build is tied to the saved model by running that model's exact batch-`192` command to its step-100 line first. No bar changes. Decision review by the top [claude] session.
2. **The pass rule also needs the control to fail** (`2026-11-30`, before the run, from the first fitness read). A pass needs `c0` to fail bar 1, bar 3 and the off-panel line. The change can turn a pass into "anything else" and never the reverse: a gain the control also shows is not the look-back's (L-010). Decision review by the top [claude] session.
3. **Bar 2 is read as written** (`2026-11-30`, before the run). Both pairs must differ within `48` reply tokens. Two identical replies fail it, a pair of identical correct answers included.
4. **The host check runs beside the GPU run, not before it** (`2026-11-30`, before the run). Plan step 4 is no gate of step 5: it is not in the cancel probe. The table's wiring is checked before any arm starts by the parity gate (`20` runs with a non-zero table), the smoke and the equal untrained losses. The host check's reading is used when a result is classified. Decision review by the top [claude] session.
5. **Both arms fine-tune on a told-fact slice, and the started run is replaced** (`2026-11-30`, after the first launch, before any bar was read). Owner's words: "Yes, add it" (see "Owner approval").
   - **What changes.** The fine-tune of `c0` and of `lb` is the `TRAIN` span cut back to a whole conversation, then a slice of `83,000` generated told-fact conversations (`10,157,943` tokens); the trainer shuffles the conversations of both together. The total stays at most `50M` tokens. Pretrain, seed, batch, schedule and the four bars are unchanged. The trainer gains `--sft-mix-dir`, `--sft-mix-tokens-sha256` and `--sft-mix-mask-sha256`; without them it does what it did.
   - **Whose work.** The second [claude] session built the slice with the repo's `m-world-recall-corpus` generator and wrote the trainer change as a patch. This session applied the patch at its own head and ran the checks itself: `22` host tests pass; with the cut-back to a whole conversation switched off, `sft_mix_keeps_only_whole_train_conversations_then_the_slice` fails; restored, it passes.
   - **Why the run is started again and not continued.** The trainer cannot resume: a stage save holds weights only, and one optimizer state runs from the first pretrain step to the last fine-tune step. Three ways to act on "Yes, add it" were weighed.
     - (a) Finish the started run, then train a second pair with the slice. That is a second multi-hundred-million-token run, which D94 holds.
     - (b) Fine-tune from the started run's saved pretrain weights with a fresh optimizer. That needs new trainer code and puts a second difference between these arms and every saved model.
     - (c) Stop the started run and launch the same two arms with the slice on the same pod. One run of two arms, as the owner approved both times.
   - **(c) is taken.** Its cost: the started run's training up to the stop is thrown away, the result comes about two hours later, and the pod bills about `$4` more than the owner was shown. The started run's logs are saved first, and its recipe stays at commit `8789829904df2b7f81aeb080fa5d1cb5d7c417a8`.
   - **Not asked first.** The owner's words on what this run should train on are "Yes, add it". A question back would have left the pod billing for a run the owner no longer wanted. Decision review by the top [claude] session under CHARTER §5.1, logged for Casey. A stop cannot be undone: had the owner wanted the unamended run finished, it would have to be started again.
   - **The outcome rules change with it** (`SHEET.md` section 4). The control answering near facts no longer blocks the first outcome; the control answering far facts gets its own name; a rerun after an instrument failure needs the owner's word. The amended sheet is read by a non-author before the relaunch ([FIT.md](FIT.md)).
   - **D94.** The full-size build that follows the first outcome is held until Gate 0 passes. Nothing is rented after this pod.
