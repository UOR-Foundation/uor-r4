# REPORT: end-to-end-integration, claude-513 (workstream E, unit E14, stage 1: feasibility and measured stage balance): **GO. MEASURED CEILING 1.9× AT BOTH SHAPES, ABOVE THE 1.25× BAR AND THE 1.15× STOP LINE.** The step is a strict recurrence over positions and layers, so splitting a sequence over the independent parts of one layer cannot pay. A pipeline over layers can, because each handoff costs microseconds against about 7 ms per position.

## What did not work, first

- **Splitting independent pieces inside one layer: ceiling about 1.0×.** The independent pieces are small:
  - the four projections of a layer (rotor, key, value, query);
  - the two ReGLU branches;
  - the coarse and the fine head projections.
  - Each is one butterfly of about 10 µs (inferred, below). A handoff through global memory with a flag costs about as much, and it would be paid several times per layer and position.
- **Splitting a sequence by position: 1.0×.** Positions are a true recurrence. The shift taps read `saved_n1[t − tap]`, the attention rings advance with `cur = attn_ws_start + t`, the kv read carries `kv_ms.n_entries`, and the backward carries `dshift`. The second half cannot start before the first ends.
- **Forward and backward cannot overlap.** Backward at the last position needs the forward of every position before it, so forward and backward are serial per sequence.
- **Superseded by Step 1 below: the per-stage shares are now measured (1.90× and 1.93× ceilings).** The first draft of this report inferred them from loop structure and one throughput figure; the inferred figures in the feasibility arithmetic are kept as written and marked "inferred".
- **A subagent's first estimate said `(a) 0.9 to 1.05×` and treated the handoff as costly.** That assumed a fine-grained split. At the layer granularity it is about 0.2% of the work, as computed below (inferred, about 0.2%).

## What changed: nothing in code yet; what the code does today (read from main, `butterfly_kernels_v4.cu`)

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

- **Co-residency.** A spin-wait deadlocks if a partner block is never scheduled. 128 blocks fit on the GPU with room to spare (two blocks per SM), so on an unshared GPU both blocks are resident. With another process on the GPU, time-slicing preempts whole contexts, not single blocks, so the pair stays together. The unit adds a watchdog and E14-R tests runs next to a second GPU process. Launching cooperatively (`cuLaunchCooperativeKernel`) would make residency a checked guarantee; whether the current `cudarc` launch path exposes it is open.
- **Unequal stages.** If the per-layer time is not uniform, the pipeline runs at the speed of the slower stage. Step 1 measures it.
- **BOS resets, start-up and end-of-kernel state cross the layer split** (found in the red-team, now in the ORDER with one writer and a pair barrier each).
- **Memory-order bugs.** A missing fence gives an identical result on most runs and a wrong one rarely. The planted-defect gates and 20 repeated identity runs are the defence; they are in the ORDER.
- **The kernel is about 1,000 lines with many shared-memory buffers.** Splitting by role is a mechanical change to the loop bounds, but it touches every layer call site.

## Measurements: the measured stage balance (step 1, side build with clock counters, not merged)

Wick, RTX 4090, nvcc 13.1, batch 64, 10 steps each, source = PR 4559's kernel plus 16 lines of `clock64()` counters read by thread 0 of blocks 0 to 3 ([diff](evidence/step1/kernel-side-build.diff), [script](evidence/step1/p512.sh), [raw PROF lines](evidence/step1/p512.prof.txt) and [p1024](evidence/step1/p1024.prof.txt)). The profiled build runs at 8,961 tok/s (d512 l10) and 10,017 tok/s (d1024 l6 sk64), about the same speed as the unprofiled kernel, so the counters do not distort the split. Each number is a share of one block's cycles for a whole sequence.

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

- I read the lines cited above on main (the worktree at the head of PR 4559, which does not touch this kernel except the Givens table of E10).
- I did not run anything on a GPU for this note. No number here is a measurement of the split.

## Skills used

- `native-space-cycle` (read): the design changes only which block runs which layer; every arithmetic step stays integer and bit-identical.

## Still open

- Step 1 of the ORDER, the per-layer clock counters, decides between a 2-, 3- or 4-stage pipeline.
- Whether to launch cooperatively.
- The Cayley-Dickson unit (quaternion and octonion products for the FF and projections, TRUNK-SPEC gap F1) is the next candidate behind this one, as a feasibility note only.

## Plain summary

Right now each training sequence is processed by one group of GPU workers, which leaves half the GPU idle at our standard batch of 64. I looked for a way to use the idle half without changing any result. Splitting the work inside one step does not help, because the pieces are too small. But the model's ten layers can be run like an assembly line: one group does the first five layers for word t+1 while another does the last five for word t. The hand-off between them takes microseconds while each word takes milliseconds, so I first estimated a 1.5 to 1.8 times speedup from reading the code. I then measured how long each layer takes (see Measurements): the ceiling is 1.9 times, so the build goes ahead.

