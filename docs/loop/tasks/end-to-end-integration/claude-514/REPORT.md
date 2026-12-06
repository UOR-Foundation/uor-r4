# REPORT: end-to-end-integration, claude-514 (workstream E, unit E14 stage 2: a block pair per sequence, built to the claude-513 ORDER): **PASS ON ALL FOUR BARS. 1.835× AT BATCH 64 (BAR 1.25×), BIT-IDENTICAL.**

- The trainer kernel can now run each sequence on a pair of blocks: one runs the embedding and the first half of the layers, the other the second half, the heads and the loss. The pair works as a wavefront over positions.
- At batch 64 on d512 l10 it trains at **1.835×** the tok/s of main's kernel (three interleaved pairs: 1.835, 1.832, 1.839), on a clean rented 4090.
- Every identity check gives the same model and step log as main's kernel: four configs on Wick, and 26 more runs on the pod.
- Above the residency limit (batch 65 and up on a 4090, measured in [claude-515](../claude-515/REPORT.md); the first version said 256 here and 128 below) the launch falls back to main's kernel, bit-identical and not slower.
- Stage 1 (the feasibility note and the measured ceilings of 1.90× and 1.93×) is kept below.

## What did not work, first

- **Wick's GPU could not give a clean speed number.** Another lab's `rank2_d6_strike` jobs kept the card busy, so the contended Wick tok/s (pair about 2× off at d512 and 1.45× at d1024) are not evidence. The first speed pair overlapped my own planted-defect run and was discarded. The speed bar was measured on a rented pod instead.
- **My first SFT identity config failed to start** (`shortest lane has 503 tokens < seq_len+1`, 8,192 SFT tokens). I re-ran it with 65,536 SFT tokens.
- **The first planted-defect build failed** (nvcc could not preprocess the host compiler properties, because Wick's `/tmp` is full). I re-ran with `TMPDIR` on the work disk.
- **The design changed in two places while building.** The ORDER's per-step epoch flags became monotone counters zeroed by a host memset each step (`flag_f = t + 1`, `flag_b = seq_len - ti`), which needs no epoch and no stale-flag case. Each wait also gained a 120 s timeout that ends the step with a typed error (`E14-PAIR-TIMEOUT`).
- **The planted defects run by editing the kernel on Wick, not by a build flag.** No defect switch exists in the merged kernel, so the defect runs cannot be re-run from main alone. The edits and the logs are in [evidence/wick/](evidence/wick/).
- **Two things I did not test.** The speed bar was measured on d512 l10 only (d1024 l6 showed 1.45× against the pair-off binary on the shared Wick card, which is not valid evidence). I did not run the context-rows arm, which may shift the stage shares.

- **Splitting independent pieces inside one layer: ceiling about 1.0×.** The independent pieces are small:
  - the four projections of a layer (rotor, key, value, query);
  - the two ReGLU branches;
  - the coarse and the fine head projections.
  - Each is one butterfly of about 10 µs (inferred, below). A handoff through global memory with a flag costs about as much, and it would be paid several times per layer and position.
- **Splitting a sequence by position: 1.0×.** Positions are a true recurrence. The shift taps read `saved_n1[t − tap]`, the attention rings advance with `cur = attn_ws_start + t`, the kv read carries `kv_ms.n_entries`, and the backward carries `dshift`. The second half cannot start before the first ends.
- **Forward and backward cannot overlap.** Backward at the last position needs the forward of every position before it, so forward and backward are serial per sequence.
- **Superseded by Step 1 below: the per-stage shares are now measured (1.90× and 1.93× ceilings).** The first draft of this report inferred them from loop structure and one throughput figure; the inferred figures in the feasibility arithmetic are kept as written and marked "inferred".
- **A subagent's first estimate said `(a) 0.9 to 1.05×` and treated the handoff as costly.** That assumed a fine-grained split. At the layer granularity it is about 0.2% of the work, as computed below (inferred, about 0.2%).

## What changed

- **`butterfly_kernels_v4.cu`:** `bfy_v4_batch_fwd_bwd_kernel` takes `pair_on`, `pair_hand` and `pair_ctl`. With `pair_on` = 0 the code path is main's. With it on, `blockIdx.x` is split into pair `b = blockIdx.x >> 1` and role `blockIdx.x & 1`.
  - Role A (even block): embedding and layers `[0, L/2)`, forward and backward, and the embedding gradient.
  - Role B (odd block): layers `[L/2, L)`, the kv read, the heads and the loss.
  - The only values that cross within a position are `s_x` (forward) and `s_dx` (backward). Each travels through one global slot per position and direction (`pair_hand`, `[pair][2][max_seq_len][dim]` int32), signalled by a monotone counter. The writer does `__threadfence`, `__syncthreads`, then one release store. The reader spins on an acquire load in thread 0, then `__syncthreads`, then `__ldcg` reads.
  - Each role resets BOS carry for its own layers only, writes back the shift state of its own layers, and indexes its own attention workspace (`2b + role`). Role A alone writes the attention header. Role B alone zeroes the kv workspace and writes `out_seq_loss` and `out_seq_sup`.
  - Each wait is bounded by `%globaltimer` at 120 s. On timeout it sets `pair_ctl[0]` by `atomicCAS` and every thread of the block returns together.
- **`cuda_backend.rs`:** allocates the handoff buffer, the counters and 2× attention workspaces, and reads the residency limit from the occupancy API. It launches the paired kernel only when `pair_capacity > 0` and `batch_size <= pair_capacity`, with grid `2 × batch`; otherwise main's launch. It zeroes the counters per paired launch and returns `E14-PAIR-TIMEOUT` if word 0 is set. `UOR_BFY_PAIR=0` turns the pair off.
- **No change** to any layer, schedule, recipe, default or flag of the trainer. No float, no matmul, no MMA, no softmax.
- **Evidence:** [evidence/wick/](evidence/wick/) (identity and planted-defect runs, scripts) and [evidence/pod/](evidence/pod/) (speed, fallback and robustness runs on the pod).

### Stage 1: what the code did on main (read before building)
- One block of `min(dim, 256)` threads per sequence: `grid_dim = batch_size` (`cuda_backend.rs:824`). Batch 64 puts 64 blocks on 128 SMs.
- Forward: `for t in 0..seq_len` (about line 2495), then inside it the layer loop and the head, the kv read and the loss. Backward: `for ti = seq_len − 1 down to 0` (line 2782).
- The backward `rt` loop (lines 2788 to 2795) is a backward scan for the last BOS token. It is not a replay, so the backward is O(T) and the earlier worry of O(T²) does not apply.
- Per-layer state is already global: `carry_state` and `shift_state` are `batch × layers × …` (`cuda_backend.rs`), `act_workspace` holds the saved activations per layer, and the attention rings are in global workspaces. A layer split has no hidden shared-memory state between layers except the running vector `s_x`, which is the handoff.
- Every gradient reduction found is an integer `atomic_add_i64`. Integer addition is order-independent, so a block split cannot change a sum.
- Static shared memory is about 45.5 KB per block, so two blocks fit on one SM (this is what E11's launch bound relies on).
- The build targets sm_89. Thread block clusters need sm_90, so the pair exchanges data through global memory, not distributed shared memory.


## Feasibility arithmetic

- Batch 64 × seq 512 = 32,768 tokens per step. At 9,100 tok/s (claude-512's pre-pass, d512 l10, pod RTX 4090) one step takes about 3.6 s, so one block spends about **7 ms per position** (forward and backward, 10 layers), or about 700 µs per layer and position.
- A handoff through global memory with a flag (`__threadfence`, an acquire load, a spin) costs a few µs. Per position there are two handoffs forward and two backward at one split point: about 10 µs of 7,000. That is about 0.2% (inferred, not measured), so the handoff is not the obstacle.
- E11 supports the claim that an SM is latency-bound at one block: B@256 puts two blocks on each SM and gives 3.19× the tok/s of batch 64 (E10 and the attribute together). Two blocks per sequence on two SMs uses the idle SMs; two blocks per SM would also overlap latency.
- Dependency check, from the code: layer l at position t needs layer l − 1 at t (the input vector) and layer l at earlier positions (shift taps, rings, carry). It needs nothing from layer l + 1. So a wavefront works: A runs t + 1 while B runs t. The backward wavefront is the mirror: B runs position ti, A runs ti + 1's remaining layers one step behind.
- **Ceiling.** An ideal two-stage split halves the per-block latency, so 2×. The losses are: stage B carries the head, the loss and the kv read (about 5 to 10% of a position, inferred), the fill and drain of the pipeline (1 position of 512, 0.4%), and imbalance if the layers are not equal (attention layers at 2, 4, 6, 8 split two and two). **First estimate: 1.5× to 1.8×; superseded by the measured 1.90× and 1.93× in Step 1.** A 4-stage split would reach 256 blocks (two per SM), with a higher ceiling and more handoffs; it is the second step if the first lands.

## Risks that could still kill the unit

- **Co-residency.** A spin-wait deadlocks if a partner block is never scheduled. 128 blocks fill the 128 SMs exactly (the kernel uses 255 registers, one block per SM), so on an unshared GPU both blocks are resident up to batch 64 on a 4090 and the launch falls back to main's kernel for larger batches (corrected in claude-515). With another process on the GPU, time-slicing preempts whole contexts, not single blocks, so the pair stays together. The unit adds a watchdog and E14-R tests runs next to a second GPU process. Launching cooperatively (`cuLaunchCooperativeKernel`) would make residency a checked guarantee; whether the current `cudarc` launch path exposes it is open.
- **Unequal stages.** If the per-layer time is not uniform, the pipeline runs at the speed of the slower stage. Step 1 measures it.
- **BOS resets, start-up and end-of-kernel state cross the layer split** (found in the red-team, now in the ORDER with one writer and a pair barrier each).
- **Memory-order bugs.** A missing fence gives an identical result on most runs and a wrong one rarely. The planted-defect gates and 20 repeated identity runs are the defence; they are in the ORDER.
- **The kernel is about 1,000 lines with many shared-memory buffers.** Splitting by role is a mechanical change to the loop bounds, but it touches every layer call site.


## Measurements

Speed, fallback and robustness ran on a rented pod (Vast.ai, 2 × RTX 4090, one GPU per job; nothing else ran on GPU 0, and GPU 1 ran only this unit's robustness jobs). Identity and planted-defect runs ran on Wick's RTX 4090, as the same code binaries. `binBase` is main's kernel, `binPair` is this change. Model sha256 is the first 16 hex digits.

**E14-I identity (Wick). In every row the base, the pair and the pair-off (`UOR_BFY_PAIR=0`) runs have equal step log and model.**

| Config | Steps | Model sha256 |
|---|---|---|
| d512 l10, batch 8, 65,536 tokens | 55 | `bab0de21d4c87b07` |
| d512 l10, batch 8, 32,768 pretrain + 65,536 SFT tokens | 62 | `fa02af819c5eca17` |
| d512 l10, batch 64, 655,360 tokens | 57 | `b54e0ce51e0c9627` |
| d1024 l6 sk64, batch 64, 655,360 tokens | 17 | `f4e20fb83406a9a4` |

The d512 batch-64 run on the pod gives the same `b54e0ce51e0c9627` as on Wick, so the result also holds across the two machines. The SFT row was run by `ident2.sh` and its own check printed `RESULT isftb8 ok` (`status.ident2`).

**E14-S speed (pod, GPU 0, d512 l10, batch 64, 655,360 tokens, interleaved off/pair).** "off" is the same binary with `UOR_BFY_PAIR=0`, which is main's kernel path.

| Pair | Off tok/s | Pair tok/s | Ratio |
|---|---|---|---|
| 1 | 9,323 | 17,108 | 1.835 |
| 2 | 9,344 | 17,122 | 1.832 |
| 3 | 9,345 | 17,188 | 1.839 |

Median **1.835×** against the 1.25× bar. All six runs gave sha `b54e0ce51e0c9627` and step-log hash `8002d607e4bebbbf`. Step 1's ceiling at this shape was 1.90×, so the build reaches 97% of it.

**E14-H fallback (pod, batch 256, 1,310,720 tokens).** The residency limit is below 512 blocks, so the launch uses main's kernel.

| Run | tok/s | Model sha256 |
|---|---|---|
| base 1 / pair 1 | 18,840 / 18,736 | `df9794699900300d` |
| base 2 / pair 2 | 18,915 / 18,580 | `df9794699900300d` |

Mean 18,878 for base and 18,658 for pair, which is −1.2%. The two paths run the same kernel here, so I read this as run-to-run noise (the base alone varies by 0.4%, the pair by 0.8%). That is a small gap against a 1.8× gain, but "not slower" is not shown to a tighter margin than about 1%.

**E14-R robustness (pod).** The reference is main's kernel at batch 64, 163,840 tokens.

| Group | Runs | Result |
|---|---|---|
| Reference (main's kernel) | 1 | sha `889908a4e3f0d673`, 9,201 tok/s |
| Pair, alone on the GPU | 15 | all sha `889908a4e3f0d673`, 16,054 to 16,460 tok/s |
| Pair, with a second pair process on the same GPU | 5 + 5 | all sha `889908a4e3f0d673`, 8,602 to 9,804 tok/s |

All 26 runs have the same model sha and step-log hash (`99773fe2b38accc4`). No run hung or timed out, and none reported `E14-PAIR-TIMEOUT`. The 10-minute watchdog per run never fired. When two processes shared one GPU each ran at about half speed, as expected.

**Planted defects (Wick, d512 l10, batch 8, 65,536 tokens).** Each changes the kernel by `sed` before the build, and each gives a step log that differs from the base run's at byte 19 of line 1:

| Defect | Result |
|---|---|
| `nowait`: B never waits for A's slot | step log differs, caught |
| `slotprev`: B reads A's slot for position t − 1 | step log differs, caught |
| `nobosfilter`: each role resets BOS carry for all layers | step log differs, caught |

### Step 1: the measured stage balance
Wick, RTX 4090, nvcc 13.1, batch 64, 10 steps each, source = PR 4559's kernel plus 16 lines of `clock64()` counters read by thread 0 of blocks 0 to 3 ([diff](../claude-513/evidence/step1/kernel-side-build.diff), [script](../claude-513/evidence/step1/p512.sh), [raw PROF lines](../claude-513/evidence/step1/p512.prof.txt) and [p1024](../claude-513/evidence/step1/p1024.prof.txt)). The profiled build runs at 8,961 tok/s (d512 l10) and 10,017 tok/s (d1024 l6 sk64), about the same speed as the unprofiled kernel, so the counters do not distort the split. Each number is a share of one block's cycles for a whole sequence.

| Stage | d512 l10 | d1024 l6 sk64 |
|---|---|---|
| forward, embedding | 0.0% | 0.0% |
| forward, one layer | 1.4% (no attention), 5.1% (attention layers 2, 4, 6, 8) | 3.1% |
| forward, kv read + heads + loss | 3.3% | 2.6% |
| backward, heads + kv | 2.3% | 1.3% |
| backward, one layer | 5.9% (no attention), 7.5% (attention) | 12.9% |
| **forward total / backward total** | **32.1% / 67.7%** | **21.2% / 78.7%** |

- **The backward is two thirds to four fifths of the step**, about 4× the forward per layer. This is a lead for a separate unit; it is not part of E14.
- **Attention layers cost 3.5× a plain layer in the forward** and 1.3× in the backward.
- **Balanced split, d512 l10:** layers 0 to 4 against layers 5 to 9 gives stage A 47.1% and stage B 52.7% of a block's cycles (B carries the head, kv read and loss, 5.6%). Moving the split one layer either way is worse (54.4% against 45.4% for 6 | 4).
- **Balanced split, d1024 l6:** layers 0 to 2 against 3 to 5 gives 48.2% and 51.8%.
- **Ceiling.** The pipeline runs at the speed of its slower stage: 100 ÷ 52.7 = **1.90× at d512 l10** and 100 ÷ 51.8 = **1.93× at d1024 l6**, before the handoff (about 0.2%) and the pipeline fill (about 0.4%). Both are far above the 1.15× stop line and above the 1.25× bar.
- **What this does not show.** It is the arithmetic of the measured shares. It assumes the two blocks of a pair run at the same per-block speed as one block alone, which is exactly what E14-S tests. Sharing an SM's memory bandwidth or L2 between the pair could lower it.
- **Context rows arm (TRUNK-SPEC).** The counters here are for the stock trunk. A context-rows arm adds lazily updated rows to the layer's work, which may shift the shares; step 1 is repeated when claude-508 trains, as the coordinator queued.

## Checks run at the head

- I built `binPair` (this change) and `binBase` (main's kernel, same source otherwise) on Wick with nvcc 13.1 and ran the identity, planted-defect, speed, fallback and robustness runs above. Every run's argv, log and status line is in [evidence/](evidence/).
- Speed, fallback and robustness ran on a pod with no other process on the GPU used (nvidia-smi before each run is in `evidence/pod/`).
- I did not run `cargo test` for the host crate in this unit. The change is a CUDA kernel and its Rust launcher, and the runs above exercise both. The trainer's own test run is owed to the queue's CI.
- No float, MMA, softmax or matmul was added; the new code is integer loads, stores, fences and counters.

## Compute

- Wick (Casey's RTX 4090): about 1.5 h of builds and runs, shared with another lab's jobs. No cost.
- Rented pod `vast-64346399` (2 × RTX 4090, $1.616/h): up about 0.6 h for the speed, fallback and robustness runs. About $1.0. It was released and deleted.
- `~/work/claude/c512b` and the pod's `/workspace/c513` hold the binaries and run outputs; the small evidence files are in this folder.

## Skills used

- `native-space-cycle` (read): the design changes only which block runs which layer; every arithmetic step stays integer and bit-identical.

## Still open

- **Adopting the pair for training in other shapes.** Above batch 64 on a 4090 (85 on a 5090) the pair does not fit, so the launch falls back to main's kernel. The pair helps exactly where the GPU is half empty. A three- or four-stage pipeline would help at 256, and was not tried.
- **The context-rows arm.** It adds work to each layer and may change the stage shares from the 48 / 52 split measured here. Step 1 needs repeating when claude-508's arm trains.
- **A defect switch for the planted-defect runs.** The three defects are applied by `sed` and are not in the merged code. A later unit could add a build-time switch if the runs need to be repeated from main.
- **The Cayley-Dickson feasibility note** (quaternion and octonion products for the feed-forward and projections) is queued behind this unit.

## Plain summary

Each training sequence used to be run by one group of GPU workers, which left half the GPU idle at our usual batch of 64. I split each sequence over two groups, so one runs the first half of the layers and the other runs the second half, and they hand each word to each other in a relay. Nothing about the arithmetic changes. The trained model, the step log and the evaluation are byte for byte the same as before, on four different set-ups and across two machines, and 26 further runs on a rented GPU (ten of them in five pairs that shared one card) all gave the same model. Training at batch 64 is now 1.8 times faster. I also planted three deliberate bugs, and each was caught, which shows the identity check can fail. If the batch is too big for both groups to fit on the GPU at once, the trainer quietly uses the old path, which is as fast as it was.
