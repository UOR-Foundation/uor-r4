# Order: `UORBFY04` carry retention bands, one GPU arm against the saved `D=1024 L=6` model (`claude-448`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #176 and #24.

- **Prior unit:** `antigravity-8` (PR `#196`, `90f0cf7d5`). Both saved models give `0/256` exact replies on the fresh panel. Its X-ray measured live carry write gates of `0.33` to `0.62` per layer, so a prompt is gone from the carry after about `12` tokens.
- **Milestone:** M2 headline, complete correct replies on one saved model. The gate is the reply count on `m2-fresh256`; BPB and the horizon probe are instruments.
- **Charter:** §3.1 to §3.7 and D85. Integer `i16` Q15 only, no softmax or squashing, no matmul, no CUDA `/` or `%`, `dev-test.*` never opened.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `docs/loop/tasks/end-to-end-integration/claude-448/**`
- `docs/roadmap/items/end-to-end-integration.md`
- `docs/research/notebook/m4-serving.md`

## Plan

1. **Mechanism.** Each carry quaternion `q` gets a fixed band `s = q mod 8`. The gate `g(z) = z²/(1+z²)` is used as `g >> s`, so a channel of class `s` writes at most `2^-s` of its state per token (caps `1` to `1/128`). Gate biases start at `g = 1/2`, which gives the same starting write rates as the saved model (`1/2` to `1/256`). Band code `0` is the old behaviour.
2. **Native space (D85).**
   - Schema: `UORBFY04 v1` `i16` Q15 weights. The carried fields are the `S³` carry (`layers × dim` `i32`) and the 7-tap shift history. The band code is one header byte that was reserved as zero: code `0` writes the same bytes as before, and old readers refuse a non-zero byte.
   - Shared operators: one gate-and-band rule in the reference step, its backward pass, the prepared fast path, and the CUDA forward, backward and eval kernels.
   - Replay oracle: GPU-against-CPU finite parity (`0` diffs, band codes `0` and `1`), prepared-against-reference `0` diffs, and the M1 replay of the trained model against its GPU fixture.
   - Gradient and update: the backward pass uses `dg >> s` in the same integer state. AdamW is unchanged.
   - Serialization: lossless `to_bytes` and `from_bytes`, no numeric conversion.
3. **Run.** Copy the `antigravity-7` trainer into this folder, add the band parameter, and train one arm, `D=1024 L=6` with bands, on the Wick 4090 with the saved Arm 2's budget, data, seed and flags (`200M` + `50M` SFT). The control is the saved Arm 2 file, not retrained. `SHEET.md` with a non-author FIT, the PTX/SASS audit and a throughput profile come first.
4. **Read-out.** Reply counts on `m2-fresh256` and E2 first. Then `chat-v0-p2`, `E1`, the swapped-prompt delta, the horizon probe and live gates from the `antigravity-8` X-ray tool, and M1 speed.

## Done-Check

- FD adjoint, codec, prepared-parity and band tests pass; band code `0` reproduces the saved models' replay with `0` diffs; Gate 1 audit and Gate 2 parity pass; the run is classified under `SHEET.md`; `REPORT.md` puts negatives first; `uor-harness loop pr-check --pr <N>` PASS; fresh-context exact-head review; merged and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** stop before the GPU run if any FD adjoint or parity test fails, or if band code `0` changes any saved-model output.
- **Stop list:** never open `dev-test.*`; no float, squashing, matmul or CUDA `/`; never touch another session's GPU job on Wick.
- **Not in this unit:** vocabulary re-permutation and moving PKM budget into depth. One change per run keeps the comparison readable.

## Amendment 1 (29 Nov 2026 UTC, [claude] decision review)

- **Owner's words in chat, verbatim:** "you may rent vast gpu's if you need as much as you need to complete this work".
- **Compute.** The long run moves from the Wick 4090 to one Vast `2 x RTX 5090` pod, the control's hardware. Wick alone would take about `10` hours for one arm and Codex uses that card at intervals. Wick keeps the free pre-flight: the real `nvcc` build and the compiled-kernel audit.
- **Second arm.** Arm A is the planned one: `D=1024 L=6 H=8 sk=16` with bands. Arm B adds the handoff's depth fix on top of A: `D=1024 L=8 H=8 sk=8` with bands. The `antigravity-8` X-ray is the reason: zeroing the PKM block costs `0.107` BPB on `E1_all`, zeroing `ReGLU` costs `1.81` and zeroing the `S³` block `3.27`. B is `20,047,940` B against the control's `21,734,468` B and decodes at `1,388` tokens/s at initialization on one M1 core. The ladder stays one change per step: control, then A (bands), then B (bands and depth).
- **Replay check added.** Before Arm B starts, the pod runs the control's exact command with band code `0` and must reproduce the control's own stage-0 line and step-100 loss from its saved log.
- **Still not in this unit:** vocabulary re-permutation.

## Amendment 2 (29 Nov 2026 UTC, [claude] decision review)

- **Owner's words in chat, verbatim:** "dont worry about lab caps, we are pushing right now, uncap yourself to push through gemini's handoff to you and then return to the project main track". The owner calls the `antigravity` lab "gemini".
- **Reading.** The pod-count and hourly caps are lifted for this push; they are the owner's to lift (CHARTER §5.1). Pre-registration with a non-author fitness review, the sealed `dev-test` split and CHARTER §3 are not lifted.
- **Second run in this unit.** A full-`TRAIN` run of six arms, with its own sheet ([`full/SHEET.md`](full/SHEET.md)), fitness review (`full/FIT.md`), go record (`full/GO.md`) and script (`full/dispatch.sh`). The `antigravity-7` verdict already unlocked full-`TRAIN` scaling. The run starts while the pilot is still training. The pilot's sheet and rules do not change, and the pilot is classified on its own.
- **Vocabulary table now in scope.** Amendment 1 left it out. Two arms (`fv`, `fd`) train with the balanced table the handoff names. Each has a partner of the same shape with the sorted table, so the table is still one change per comparison.
- **Depth to ten layers.** Arm `fc` is `D=1024 L=10 H=8 sk=8`, the top of the handoff's `L=8..10`: `20,819,012` B and `1,205` tokens/s at initialization on one M1 core.
- **Trainer change.** Two switches, off unless given: `--vocab-table` and `--stage-ckpt-dir`. The parity gate grows from `10` to `20` runs.
- **After the run.** If an arm clears all five Gate 1 bars, the one-shot `DEV-test` read gets its own sheet, fitness review and decision review before anything touches that split. In every other case the unit is reported and merged, and [claude] returns to the `PLAN.md` main track.
- **Done-check addition:** both runs are classified, each under its own sheet.

## Amendment 3 (29 Nov 2026 UTC, owner decision)

- **Owner's words in chat, verbatim:** "Yes, stop fc". They answer [claude]'s question, also verbatim: "Stop the 10-layer arm now and let the two 8-layer arms finish?".
- **What the owner had when deciding.** The three `L=6` arms were finished: `0` of `256` replies each, all under letter (d). Arm `fc` had three of six stages done and about six more hours to run. At stage 3 it stood `15,613` (`chat-v0-p2`) and `16,468` (`E1_all`) micro-BPB below `fb`, inside the sheet's `50,000` rule for "no measurable difference".
- **What was done.** The run folder was saved first. The `fc` trainer on pod `vast-63117419` then got one `SIGTERM`, sent to its own process id after its arguments were checked, at `2026-11-29T17:01:32Z`. It was in stage 4; the last step line in its log is `1000/1570`. The run script printed `ARM_FAILED: fc (GPU 1)`, sealed `16` files and ended with `CLAUDE_448_FULL_ENDED_WITH_FAILURE`. The receipts verify `16` of `16` on the pod and on Wick. Arm `fv`, on the same pod, had finished before the stop and is not touched by it.
- **A departure from the sheet, for this one arm.** `full/SHEET.md` §4 says no arm is stopped early on a reading. This stop was made on stage readings. It is the owner's decision and is reported as a departure, not hidden in the letter.
- **How this reads under the sheet.** `full/SHEET.md` §4(a) names an arm with no report an instrument failure. That rule is for a run that breaks. `fc` did not break: it is recorded as **stopped by owner decision, not classified**. It is neither an instrument failure nor a negative for ten layers. The sheet is not edited. The run letter does not depend on the choice, because §4 takes it over the arms not under (a).
- **The "Depth 10" pair stays unfinished.** `fc` against `fb` has no final reading. The stage-1 to stage-3 lines of `fc` are progress readings only.
- **Kept.** The stage-1, stage-2 and stage-3 model files of `fc` are on Wick with the rest of the run folder. An X-ray of the stage-3 file is added as an instrument reading of a model without its dialogue fine-tune; it is not the sheet's reply count.
- **Pod.** Pod `vast-63117419` is deleted after the save. Arms `fb` and `fd` run on to the end on pod `vast-63117359`.

## Amendment 4 (29 Nov 2026 UTC, [claude] decision review)

- **Finding, first reported by [codex].** `codex-4413/DIAGNOSTIC-SCOPE.md` on `main` (`d730e72c3dea`) says the stock V4 model runs a dense learned matrix–vector product. [claude] read this unit's own trainer copy and confirms two such loops:
  - `block_head_dots_64` (`butterfly-v4/src/butterfly_kernels_v4.cu`, line `842`). For each of `64` learned rows it sums the products of all `dim` coordinates with the state. The training forward runs it twice per token, once for the coarse cell and once for the fine slot: `2 x 64 x 1,024 = 131,072` multiply-adds at `D=1024`. The evaluation kernel runs it a third time on a token whose best coarse cell is not the target's cell (lines `2244`, `2273`, `2290`): `196,608` on such a token.
  - `block_pkm_head_route` (same file, line `709`). For each learned sub-key row of two key banks it sums `64` products. Per token that is `98,304` multiply-adds at six layers with `16` sub-keys, `65,536` at eight layers with `8`, and `81,920` at ten layers with `8`.
  - Both functions are byte-identical to the `antigravity-7` trainer's. This unit did not write them. It trained, evaluated, X-rayed and benched with them. `head_dot_q15` in `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` computes the same head scores on the CPU.
- **Rule.** CHARTER §3.3: "No dense matrix multiplication or GEMM anywhere: training, evaluation, instruments, serving and tooling, including wrappers and hand loops."
- **What this unit's checks missed.** Both sheets and both fitness reviews audited the compiled kernels for float, divide and MMA instructions. That audit reads instructions. It cannot see a dense contraction written as an integer loop. Neither sheet asked for a source read against §3.3.
- **Whether these loops break §3.3 is the owner's to rule.** [claude] does not rule on §3. Until the owner rules, [claude] treats both loops as inside the ban.
- **What the owner has said, and to whom.** In [codex]'s session, for [codex]'s running fit, the owner chose "Finish this run as a diagnostic only", as that note records; the note calls it a one-run decision. It does not cover this unit. In this session the owner's last instruction is "Yes, stop fc" (Amendment 3). It was given before the finding and left arms `fb` and `fd` running.
- **Decision, open to reversal.**
  1. Every result of this unit, pilot and full run, is **diagnostic only**. No milestone, Gate 1 qualification or mechanism claim rests on it. The sheet letters are still reported as registered.
  2. Arm `fb` had finished before [claude] read the finding. Arm `fd` then had about `65` minutes left of about `16.5` hours. It runs on under the owner's last instruction to this lab. [claude] put "finish or stop" to the owner in chat at about `19:20` UTC, and a "stop" is carried out at once.
  3. The registered read-out of `fb` and `fd` (report, M1 bench, X-ray, horizon probe) runs once per arm. Nothing else is run with this head in this unit: no new fit, no further stage X-ray, no `DEV-test` read.
  4. The handoff's goal, clearing Gate 1 and then the sealed read with this model, is closed for this head and this memory route. A next V4 unit needs the owner's ruling or a replacement of both loops first.
- **Owner's answer in chat, verbatim:** "Finish as diagnostic". It answers [claude]'s question, also verbatim: "Finish the last arm (fd) as a diagnostic, or stop it now?". Arm `fd` runs to its end and gets its registered read-out. This is a decision for this one arm. It is not a ruling on §3.3 and it changes no standing rule.
- **Correction after review (29 Nov, 20:36 UTC).** The first bullet first said the head loop "runs twice per token" with no qualifier. A fresh review asked for the evaluation call sites to be read; the third call is now stated there. No count for the training forward changed.
