# Pre-registration sheet: `UORBFY04` carry retention bands, two arms against the saved `D=1024 L=6` model (`claude-448`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #176 and #24.

## 1. Why this run now

- **Milestone.** M2 counts complete correct replies on one saved model. The saved `antigravity-7` Arm 2 model (`D=1024 L=6`, `21,734,468` B, sha256 `e0100cc7b03bbeb7a39f9080816f03221ec13f87740ff7c0a5b32f18f8f5e871`) gives `0/256` on `m2-fresh256`.
- **What the X-ray found** (`antigravity-8`, PR `#196`). The live carry write gates average `0.33` to `0.62` per layer, so a prompt is gone from the carry after about `12` tokens. Zeroing the PKM block costs `0.107` BPB on `E1_all`; zeroing `ReGLU` costs `1.81` and zeroing the `S³` block `3.27`.
- **The change.** Each carry quaternion `q` has a fixed band `s = q mod 8`, and its gate is used as `g >> s`. A channel of class `s` can write at most `2^-s` of its state per token. Band code `0` is the old behaviour, bit for bit.
- **Known limit before the run.** The backward pass is an approximate gradient. In a `32`-wide test model, single gate-bias gradients agree in sign with a finite difference about `98%` of the time without bands and `87` to `92%` with them; the misses sit in the slow classes. The whole gate-bias gradient was a descent direction in `36/36` probes. Whether training still fits as well at full size is one thing this run measures.

## 2. Design

- **Control (not retrained):** the saved Arm 2 file above. Its numbers, from its committed report, on its `best_model` (stage 3):

| Reading | Control |
|---|---:|
| `chat-v0-p2` | `2,037,447` |
| `E1_all` | `2,256,247` |
| `E1_nov` | `2,213,205` |
| Shuffled-prompt delta (95% interval) | `+3,972` (`2,939` to `4,952`) |
| Gold end-of-answer ranked first | `24/82` |
| `E2` natural end / four-gram loops, of `200` | `22` / `178` |
| `E3` complete replies, of `256` | `0` |
| One M1 core (`antigravity-8` fast path) | `1,887` tokens/s |

- **Arm A (GPU 0):** `D=1024 L=6 H=8 sk=16`, band code `1`. One change against the control. `21,734,468` B.
- **Arm B (GPU 1):** `D=1024 L=8 H=8 sk=8`, band code `1`. One change against A: PKM sub-keys halved, two layers added. `20,047,940` B; `1,388` tokens/s at initialization on one M1 core.
- **Shared protocol, identical to the control:** `--loss-k 64 --pretrain-tokens 200000000 --pretrain-stages 2 --sft-tokens 50000000 --sft-eos-shift 2 --batch 192 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128`, `ReGLU` branches `4`, carry kept across chunks, reset on `<BOS>`. `best_model` is the stage with the lowest `DEV-tune E1_all`; it may be a pretraining stage. When it is, the report also carries the last stage in `unwrapped_eval_sft_cold`; that block is reported and decides nothing.
- **Banded initial state:** every gate bias starts at `32,767` (`g = 1/2`), so the starting write rates are `1/2` to `1/256` by class. The control started from the same rates through its bias ladder.
- **Inputs, pinned by SHA-256 inside the trainer:** `train.tokens.u16`, `train.mask.u8`, `dev-tune.{tokens.u16,mask.u8,novel.u8,absent.u8}`, `id-bytes.u8`, `chat-v0-p2/heldout.u16`, `tokenizer.json`, `m2-fresh256/{inputs,labels}.json`. Only these files are copied to the pod. `dev-test.*` is never copied and never opened.
- **Source:** the trainer in `claude-448/butterfly-v4`, a copy of the `antigravity-7` trainer plus one device helper, one kernel parameter and the `--carry-band` flag. `dispatch.sh` runs everything below.

## 3. Gates before training, and budget

- **Gate 1, compiled-kernel audit:** `0` PTX float, divide or MMA lines; `0` arithmetic SASS float or MMA; `3/3` kernels present; static shared memory at most `49,152` B per kernel. Fail-closed. Pre-flight on Wick (`sm_89`, CUDA `13.1`): pass, `46,512` B.
- **Gate 2, finite GPU-against-CPU parity:** `0` diffs on `10` cases, the `5` `antigravity-7` configurations each with band codes `0` and `1` (loss, gradients, carried state, weights, optimizer state, reload, eval masses, greedy tokens, prepared fast path). Fail-closed.
- **Band-off replay prefix:** the control's exact command with `--carry-band 0` must print the control's stage-0 line (`chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180`) and its step-100 loss (`win_loss_q15=1154802`). Fail-closed: a mismatch stops Arm A and Arm B never starts.
- **After training, per arm:** cold reload equals the saved model; CUDA greedy tokens equal the prepared CPU path on a `2,048`-token context plus `128` generated; then the M1 `bench-cpu` replay against that fixture, `0` diffs, `7`-run median.
- **Noise and seeds.** One seed per arm, the control's (`20261128`). The M2 count is read on `256` fresh rows. `chat-v0-p2` carries a `512`-window 95% interval; on the control its half-width is `20,297`, and the `50,000` step in rule (d) is about `2.5` times that. `E1_all` (`51,490` targets) has no interval in the report, so it never decides a rule alone: rule (d) pairs it with `chat-v0-p2` or with the shuffled-prompt interval. Between arms it picks the carried-forward arm only on an exact `chat-v0-p2` tie, and the depth reading needs it together with `chat-v0-p2`. A reading under rule (d) or in the arm comparison is a single-seed measurement and is reported as one.
- **Controls.** The saved model of section 2: same data, seed, protocol and token budget, band code `0`. Inside the reply panel, the `no_memory` and `role_swapped` arms. For `E1_nov`, the `3.99 GB p4.d11` count table (`1,717,007`).
- **Budget:** one Vast `2 x RTX 5090` pod, at most `$2.50/h`, inside the caps of `4` pods and `$8/h`. Expected about `10` hours (A about `6.6` h, B about `8.8` h, plus set-up) and `$15` to `$25`. Lease `14` hours. A completion watcher runs on the laptop; results go to Wick ZFS and the pod is deleted when the run ends (L-004). A healthy run is never cancelled for time; the lease is renewed.

## 4. Decision rules

Each rule is read per arm on that arm's one saved `best_model`. The rules are exclusive and are tried in order.

Every number but the M1 speed is read from the arm's own report file. `S` is `stages[best_stage]` and `U` is `unwrapped_eval_best_cold`. The M1 speed is read from `evidence/m1_bench_<arm>.json`, which `bench-cpu` writes on the M1 from the saved file and its replay fixture (`7` runs):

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

- **(a) `INSTRUMENT_FAILURE`:** Gate 1 fails, Gate 2 has any diff, the band-off prefix differs, the cold reload or the CUDA-against-CPU replay differs, or the M1 replay has any diff; or the arm ends with no report, or with a field of the table above missing. No reading from that arm is used; the same configuration is rerun after the repair.
- **(b) `GATE1_FULL_PASS`:** all five bars on the one file, which is under `50` MB: `chat-v0-p2 <= 1,600,000`; `E1_nov < 1,717,007` with the shuffled-prompt lower bound above `0`; `E2` pass is true; `E3` bar is true; M1 speed at least `1,000` tokens/s with both diff counts `0`. *Unlocks:* the full `737.5M`-token run and the one-shot sealed `DEV-test` qualification.
- **(c) `REPLIES_MOVED`:** not (b), and `E3` replies `>= 1` of `256`, and that count is strictly above each of the two `E3` controls. This is the M2 headline count; the control has `0`. An arm whose replies do not beat both controls falls through to (d) or (e), with its three counts reported. *Unlocks:* that arm's shape is the base for the full-size run.
- **(d) `RETENTION_OR_LOSS_PROGRESS`:** not (b) or (c), and at least one of:
  1. the shuffled-prompt lower bound is at least `9,904` (twice the control's upper bound) and `E1_all <= 2,256,247`;
  2. `chat-v0-p2 <= 1,987,447` and `E1_all <= 2,206,247` (each `0.05` BPB below the control).
  This outcome moves no milestone headline; it is a proxy and is reported as one. *Unlocks:* bands stay; the next unit works on reply formation with bands on.
- **(e) `NO_PROGRESS`:** the instrument passes and none of (b) to (d) holds. This closes this band layout at this budget (octave bands, `s = q mod 8`, `250M` tokens). It does not close multi-timescale retention. *Unlocks:* an X-ray of the banded model first; no further GPU spend on this layout before that read.

**Arm against arm.** An arm under (a) is never carried forward; it is rerun. Among arms in (b) to (e), the earlier letter is carried forward. Within the same letter the higher `E3` replies count wins. An equal count goes to the lower `chat-v0-p2`, then to the lower `E1_all`, then to A, the one-change arm; a choice made on those loss numbers is a single-seed proxy reading and is reported as one. Depth is said to help only when neither arm is under (a) and B is at least `50,000` below A on both `E1_all` and `chat-v0-p2`; that is a single-seed reading.

**Instruments, not gates.** The `antigravity-8` X-ray tool on each saved file: horizon probe, live mean write gate per layer and per band class, ablation table. Arm A's step-100 and step-200 losses are set beside the control's (`1,154,802` and `487,581`); no early stop rests on them.

TEST FITNESS: FIT
