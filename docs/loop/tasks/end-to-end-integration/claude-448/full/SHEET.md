# Pre-registration sheet: `UORBFY04` at full `TRAIN`, six arms (`claude-448`, second run)

Lab: claude. Item: [End-to-end integration](../../../../../roadmap/items/end-to-end-integration.md). References #176 and #24. The first run of this unit is the two-arm pilot in [`../SHEET.md`](../SHEET.md).

## 1. Why this run now

- **Milestone.** M2 counts complete correct replies on one saved model. The saved `antigravity-7` Arm 2 model gives `0/256` on `m2-fresh256`. The Butterfly track's Gate 1 asks one saved file under `50` MB to clear five bars before the sealed `DEV-test` split may be opened once.
- **What earlier units unlocked.** The `antigravity-7` verdict, `V4_PROGRESS_BELOW_BAR`, unlocked "forensic X-ray + full `737.5M` `TRAIN` scaling or targeted refinement". The `antigravity-8` X-ray named three candidate fixes and tested none: slow carry retention, the vocabulary table, and memory budget moved into depth. The pilot of this unit trains the first and third at the control's `250M`-token budget and is still running.
- **Owner's words in chat, 29 Nov 2026, verbatim:** "dont worry about lab caps, we are pushing right now, uncap yourself to push through gemini's handoff to you and then return to the project main track". [claude] reads this as: the pod-count and hourly caps are lifted for this push; pre-registration, the fitness review, the sealed split and CHARTER §3 are not.
- **So this run does not wait for the pilot.** It trains all three fixes on nearly all of `TRAIN` at once, with an unbanded control at the same budget.
- **Expected outcome, stated before the run.** The control stands at `2,037,447` on `chat-v0-p2` (bar `1,600,000`), `2,213,205` on `E1_nov` (bar below `1,717,007`) and `0/256` replies (bar `52/128` pairs). Its own stages gained about `0.10` BPB from `100M` to `200M` tokens. [claude] expects no arm to clear all five bars. The run is still the right one: it measures how far full `TRAIN` and each fix go, and Gate 1 cannot be judged for this model family without it.

## 2. Design

Six arms, one per GPU, all `D=1024`, `ReGLU` branches `4`, `H=8`:

| Arm | Layers | PKM sub-keys | Band code | Vocabulary table | One change against | File name stem |
|---|---:|---:|---:|---|---|---|
| `f0` | `6` | `16` | `0` | sorted | the saved control: budget only | `v4f_d1024_l6_h8sk16_band0_sorted` |
| `fa` | `6` | `16` | `1` | sorted | `f0`: bands | `v4f_d1024_l6_h8sk16_band1_sorted` |
| `fv` | `6` | `16` | `1` | balanced | `fa`: table | `v4f_d1024_l6_h8sk16_band1_balanced` |
| `fb` | `8` | `8` | `1` | sorted | `fa`: two layers added, sub-keys halved | `v4f_d1024_l8_h8sk8_band1_sorted` |
| `fd` | `8` | `8` | `1` | balanced | `fb`: table | `v4f_d1024_l8_h8sk8_band1_balanced` |
| `fc` | `10` | `8` | `1` | sorted | `fb`: two more layers | `v4f_d1024_l10_h8sk8_band1_sorted` |

- **Shared protocol:** `--loss-k 64 --pretrain-tokens 685000000 --pretrain-stages 5 --sft-tokens 50000000 --sft-eos-shift 2 --batch 170 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128`, carry kept across chunks, reset on `<BOS>`. That is `735,000,000` of the `737,542,652` `TRAIN` tokens; the trainer reads a `2,000,000`-token margin past the last span, which leaves no room for more.
- **Differences from the control's protocol:** the token budget (`735M` against `250M`), five pretraining stages instead of two, and the batch (`170` against `192`; see the throughput note). The learning-rate rule is the trainer's own and is unchanged: a `200`-step warm-up, then a straight line down to the floor over the whole pretraining phase.
- **`best_model`** is the stage with the lowest `DEV-tune E1_all` among stages `1` to `6`; it may be a pretraining stage. When it is, the report also carries the last stage in `unwrapped_eval_sft_cold`; that block is reported and decides nothing.
- **Balanced table.** `sorted` puts tokens in descending `TRAIN` frequency, so the first of the `64` coarse cells holds most of the token mass. `balanced` spreads the mass evenly over the cells (`build_frequency_balanced_vocab_perm`, in the crate since `antigravity-4`). The kernels read slots only, so the table changes no kernel. Known negative: `antigravity-4` measured `+0.306` BPB for this table in a different model with a `k=1` loss. The X-ray found the last quarter of coarse cells about a tenth as strong as the first.
- **Depth.** One M1 core at initialization: `fb` shape `1,388` tokens/s, `fc` shape `1,205` tokens/s (`20,819,012` B; [`../evidence/initbench_d1024_l10_h8sk8.json`](../evidence/initbench_d1024_l10_h8sk8.json)). The bar is `1,000`.
- **Throughput note: why batch `170`.** The training kernel launches one block per batch lane, and an RTX 5090 has `170` multiprocessors. Batch `192` puts two blocks on `22` of them, and every step waits for those. A probe on the first wave pod measured it at this run's commit, banded `L=6` shape, one batch per GPU, at step `100`: batch `170` ran at `18,090` tokens/s and batch `192` at `10,875` tokens/s, a ratio of `1.66`. The rule was fixed before the reading: batch `170` if it is at least `1.5` times the batch-`192` rate on the same pod, otherwise `192`. Batch `170` is `11%` fewer tokens per step than the control and `13%` more steps for the same tokens; nothing else in the recipe moves. The band-off prefix still runs the control's own command at batch `192`.
- **The table follows the budget.** The trainer builds either table from the tokens the run reads, so here it is built from all of `TRAIN`; the saved control's table was built from its first `252M` tokens. The untrained (stage 0) numbers of an arm therefore differ slightly from the pilot's at the same shape. This is part of the budget change and is not a separate arm.
- **Stage saves.** Each arm writes its model after every stage (`--stage-ckpt-dir`). The saves are insurance and X-ray inputs. They are never a result: only `best_model` and its report are read by the rules. A failed stage write is reported in the arm's log and the run goes on.
- **Inputs, pinned by SHA-256 inside the trainer:** `train.tokens.u16`, `train.mask.u8`, `dev-tune.{tokens.u16,mask.u8,novel.u8,absent.u8}`, `id-bytes.u8`, `chat-v0-p2/heldout.u16`, `tokenizer.json`, `m2-fresh256/{inputs,labels}.json`. Only these eleven files are copied to a pod. `dev-test.*` is never copied and never opened; the trainer has no code path that reads it.
- **Source:** the trainer in `claude-448/butterfly-v4` at commit `b657ced479af8f813493c36f6369de95a99f1970`: the pilot's trainer plus two switches that are off unless given, `--vocab-table` and `--stage-ckpt-dir`. [`dispatch.sh`](dispatch.sh) in this folder runs everything below; its build, audit and parity sections are the pilot script's, unchanged.

## 3. Gates before training, and budget

- **Gate 1, compiled-kernel audit, on every pod:** `0` PTX float, divide or MMA lines; `0` arithmetic SASS float or MMA; `3/3` kernels present; static shared memory at most `49,152` B per kernel. Fail-closed.
- **Gate 2, finite GPU-against-CPU parity, on every pod:** `0` diffs on `20` runs: the `5` `antigravity-7` configurations, each with band codes `0` and `1`, each under both vocabulary tables. Fail-closed.
- **Band-off replay prefix, on the first pod:** the control's exact command (band code `0`, sorted table, batch `192`, `200M + 50M`) must print the control's stage-0 line (`chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180`) and its step-100 loss (`win_loss_q15=1154802`). It proves that this build, with both new switches off, trains as the control did. Fail-closed on that pod: a mismatch stops its first arm and its second never starts; [claude] then stops the other pods' arms by hand before any reading is taken. The other pods build the same commit and pass Gate 2 themselves.
- **After training, per arm:** cold reload equals the saved model; CUDA greedy tokens equal the prepared CPU path on a `2,048`-token context plus `128` generated; then the M1 `bench-cpu` replay against that fixture, `0` diffs, `7`-run median.
- **Noise and seeds.** One seed per arm (`20261128`). The reply count that rules (b) and (c) read comes from `256` fresh rows (`m2-fresh256`), with its two controls on the same rows. Every between-arm reading is a single-seed measurement and is reported as one. `chat-v0-p2` carries a `512`-window 95% interval whose half-width on the control is `20,297`; the `50,000` step used below is about `2.5` times that. `E1_all` has no interval in the report, so it never decides alone.
- **Controls.** `f0` for the budget and for bands. The saved `250M` control for the effect of budget alone (`f0` against it; the batch, the stage count and the table's token counts also differ, so that reading is not a clean one-change comparison and is reported with that caveat). Inside the reply panel, the `no_memory` and `role_swapped` arms. For `E1_nov`, the `3.99 GB p4.d11` count table (`1,717,007`).
- **Budget.** Three Vast `2 x RTX 5090` pods beside the pilot's: `$2.114`, `$2.087` and `$2.157` an hour, `$6.36/h` together. While the pilot's pod is alive that is `4` pods and `$8.52/h`, above the `$8/h` cap; the owner lifted the caps for this push (section 1). Pairing: (`f0`, `fa`) on the first pod with the band-off prefix, (`fb`, `fd`) on the second, (`fv`, `fc`) on the third. Projected from the probe and from the pilot's `L=8` to `L=6` speed ratio: about `12` hours for an `L=6` arm, `16` for `L=8` and `20` for `L=10`, about `$105` for the three pods. These are projections and decide nothing. A completion watcher runs on the laptop for every pod; results go to Wick ZFS with `receipts.sha256` checked, and each pod is deleted when its arms end (L-004). A healthy run is never cancelled for time; the lease is renewed.

## 4. Decision rules

Each rule is read per arm on that arm's one saved `best_model`. The rules are exclusive and are tried in order. No rule reads a loss during training, and no arm is stopped early on a reading.

Every number but the M1 speed is read from the arm's own report file. `S` is `stages[best_stage]` and `U` is `unwrapped_eval_best_cold`. The M1 speed is read from `evidence/m1_bench_<stem>.json`, which `bench-cpu` writes on the M1 from the saved file and its replay fixture (`7` runs):

| Name here | Report field |
|---|---|
| `chat-v0-p2` | `S.bar_a.stream_basis_micro_bpb` |
| `E1_all` | `S.e1_devtune.all_answer.micro_bpb` |
| `E1_nov` | `S.e1_devtune.novel_absent_answer.micro_bpb` |
| Shuffled-prompt lower bound | `S.e1_devtune.counterfactual_prompt_shuffle.ci95_lo_micro_bpb` |
| `E2` pass | `U.e2_freerun.gate_e2_pass` |
| `E3` replies | `U.e3_m2_unwrapped.active.complete` (a reply counts when it ends by itself and the panel's answer check accepts it) |
| `E3` bar | `U.e3_m2_unwrapped.active.bar_52_of_128_pass` |
| `E3` controls | `U.e3_m2_unwrapped.no_memory.complete` and `U.e3_m2_unwrapped.role_swapped.complete` |
| M1 speed | `median_decode_tok_per_sec`, with `cuda_vs_cpu_replay_diffs` and `determinism_replay_diffs`, in the M1 bench file |
| File size | `config.artifact_bytes` in the report (the M1 bench file repeats it as `artifact_bytes`) |

- **(a) `INSTRUMENT_FAILURE`:** on the arm's pod Gate 1 fails or Gate 2 has any diff; or the band-off prefix differs on the first pod (this puts every arm of the run under (a)); or the arm's cold reload or CUDA-against-CPU replay differs, or its M1 replay has any diff; or the arm ends with no report, or with a field of the table above missing. A lost pod is this case. No reading from that arm is used; its stage saves may be X-rayed as instruments only. The same configuration is rerun after the repair.
- **(b) `GATE1_FULL_PASS`:** all five bars on the one file, whose file size is below `50,000,000` bytes: `chat-v0-p2 <= 1,600,000`; `E1_nov < 1,717,007` with the shuffled-prompt lower bound above `0`; `E2` pass is true; `E3` bar is true; M1 speed at least `1,000` tokens/s with both diff counts `0`. *Unlocks:* a separate sheet, with its own fitness review and decision review, for the one-shot sealed `DEV-test` read of that one file. This sheet opens nothing.
- **(c) `REPLIES_MOVED`:** not (b), and `E3` replies `>= 1` of `256`, and that count is strictly above each of the two `E3` controls. This is the M2 headline count; the saved control has `0`. An arm whose replies do not beat both controls falls through to (d) or (e), with its three counts reported. *Unlocks:* that arm's file is the track's base model; the count is reported as the M2 reading for this model family.
- **(d) `LOSS_BAR_REACHED`:** not (b) or (c), and `chat-v0-p2 <= 1,900,000` and `E1_all <= 2,150,000` and the shuffled-prompt lower bound is above `0`. These are the loss thresholds of the `antigravity-7` sheet's rule (c); that rule also asked for the M1 speed, which is reported here beside the letter. This outcome moves no milestone headline; it is a proxy and is reported as one. *Unlocks:* that arm's file is the track's base model for work on reply formation.
- **(e) `BELOW_LOSS_BAR`:** the instrument passes and none of (b) to (d) holds. *Unlocks:* nothing further on this model family at this size. It closes `D=1024`, `6` to `10` layers, this loss and this schedule at full `TRAIN` for Gate 1; it does not close the Butterfly-Rotor line or any of the three fixes as mechanisms.

**The run as a whole.** If every arm is under (a), nothing is carried forward: the instrument is repaired and the run is repeated. Otherwise the arm carried forward is the one with the earliest letter among arms not under (a). Within the same letter the arm with the higher reply margin wins, where the margin is its `E3` replies minus the larger of its two `E3` controls; an equal margin goes to the lower `chat-v0-p2`, then to the lower `E1_all`, then to the earlier arm in the order `f0`, `fa`, `fv`, `fb`, `fd`, `fc`. A choice made on those loss numbers is a single-seed proxy reading and is reported as one. An arm carried forward under (e) is the reference for X-ray work only and is not a base model. Whatever the letter, once the run is classified and reported [claude] returns to the `PLAN.md` main track, as the owner directed; under (b) the `DEV-test` sheet comes first.

**What each fix did, between arms.** These readings attribute; they decide nothing above. A pair is read only when neither arm is under (a). The second arm of a pair is said to **help** when its `E3` replies are higher and beat both of its own `E3` controls. It is said to **hurt** when the first arm's `E3` replies are higher and beat both of the first arm's controls. With equal replies it is said to **help** when it is at least `50,000` lower on both `chat-v0-p2` and `E1_all`, and to **hurt** when it is at least `50,000` higher on both. Anything else is **no measurable difference at one seed**.

| Fix | Pair |
|---|---|
| Bands | `fa` against `f0` |
| Balanced table | `fv` against `fa`, and `fd` against `fb`; reported as two readings |
| Memory moved into depth (`L=8`, `sk=8`; two settings change together) | `fb` against `fa` |
| Depth `10` | `fc` against `fb` |

**Instruments, not gates.** The band-aware X-ray tool on saved files and stage saves: horizon probe, live write gate per layer and per band class, ablation table. Each arm's stage lines. The pilot's results, when they arrive, are set beside this run and change none of its rules.

TEST FITNESS: FIT
