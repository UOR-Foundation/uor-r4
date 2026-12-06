# REPORT: end-to-end-integration, claude-506 (workstream E, unit E11: two-block residency at batch 256 on top of E10, with a learning-rate check)

**PASS on all three pre-registered bars, inside seed noise and on short runs only.**

- Batch 256 with `__launch_bounds__(256, 2)` trains at **3.19× the tok/s** of the batch-64 baseline. It is bit-identical to the same code without the attribute.
- At lr_q8 32,768 it reaches the same loss per token within the 2% bar (ratio 1.0146 over two seeds).
- The quality evidence is two seeds of 13.1M-token runs, measured on training loss. The two arms cannot be told apart at that noise level.

This unit merges the `--warmup-tokens` flag only. It does not change the training defaults. That follow-up is listed under Still open.

## What did not work, first

- **The two arms cannot be told apart.** Arm A's seed-to-seed delta is 15,620 q15. That is larger than the B−A gap of 6,432 (two-seed means 447,902.5 vs 441,470). The bar passes, but this unit shows only that batch 256 is not measurably worse. It does not show that the two are equal.
- **The winning lr is at the edge of the grid.** lr 8,192 → 16,384 → 32,768 gave seed-1 Q 601,611 → 554,177 → 450,427, still falling at 32,768. The ORDER forbade widening the grid in this unit. A higher lr may do better, or may diverge. That is untested.
- **The runs are short, and the bar was on training loss.** Each run saw 13,107,200 tokens. The pre-registered Q is a training-loss window; the held-out reading below (B 1.4% lower) was not pre-registered, and no replies were scored. A longer run could separate the arms either way.
- **The compute moved from the ORDER's pod to Wick.** The ORDER named the pool pod `vast-64285608`. Wick's ssh recovered before the 3.2 GB inputs finished copying, and its RTX 4090 was free, so every E11 run ran on Wick, back to back. That pod ran claude-507 (E12) at the same time. Every E11 ratio compares runs on the same machine, as the ORDER required.

## What changed

- **`--warmup-tokens N`** (`claude-485/butterfly-v4/src/main.rs`):
  - It sets warmup to N / (batch × seq_len) steps, minimum 1.
  - Absent the flag, warmup stays at the stock 200 steps, so main's behaviour is unchanged.
  - `schedule_lr_q8_v4` takes the warmup as a fifth argument. The gate0 and gate0b callers pass 200.
  - The report JSON records `warmup_steps`.
  - A unit test pins the 50-step shape at its peak, its midpoint and its end.
- **Evidence:** this ORDER and REPORT, [evidence/](evidence/) (run.status, e11.sh, e11b.sh, qwin.sh, and per-run argv.txt, gpu.txt and steps.log), and one notebook row.
- **Not merged:** the attribute and any change to the batch or lr defaults. The attribute is claude-503's one-line probe. Arm B's build applies it with sed (e11.sh).

## Measurements

Machine: Wick, RTX 4090, nvcc 13.1. Every run used the claude-499 smoke argv with `--step-log`.
- binA sha256: `382f9f55…`
- binB sha256: `0d070184…`
- Q = the supervised-token-weighted mean of `loss_q15` over the last 3,276,800 tokens, computed by `qwin.sh` from the step log. That is the last 100 steps at batch 64 and the last 25 at batch 256.

**Identity (budget S, 3,276,800 tokens, batch 256, lr 8,192, stock schedule)**

| Run | win_last | Model sha256 | tok/s |
|---|---|---|---|
| idA256 | 1,644,082 | `c9723d10…` | 18,117 |
| idB256 | 1,644,082 | `c9723d10…` | 28,830 |

- The step logs are byte-equal (`cmp`). B is 1.59× faster than A at batch 256.
- Budget S win_last 1,644,082 against batch 64's 1,186,737 is not comparable: the window covers the whole 25-step run, warmup included. The Q-window exists to fix this.

**Budget L (13,107,200 tokens, `--warmup-tokens 6553600`)**

| Run | Arm | Batch | lr_q8 | Seed | Q | win_last | tok/s | Model sha256 |
|---|---|---|---|---|---|---|---|---|
| LA64s1 | A | 64 | 8,192 | 20261128 | 449,280 | 448,389 | 9,060 | `607e0eb8…` |
| LB256lr8192s1 | B | 256 | 8,192 | 20261128 | 601,611 | 996,168 | 28,924 | `37c5db65…` |
| LB256lr16384s1 | B | 256 | 16,384 | 20261128 | 554,177 | 870,311 | 28,885 | `d621da4f…` |
| LB256lr32768s1 | B | 256 | 32,768 | 20261128 | **450,427** | 749,445 | 28,908 | `4e41ec51…` |
| LA64s2 | A | 64 | 8,192 | 20261129 | 433,660 | 433,483 | 9,099 | `f189407f…` |
| LB256lr32768s2 | B | 256 | 32,768 | 20261129 | **445,378** | 746,709 | 28,918 | `46377752…` |

- At batch 256, win_last is not the Q-window, because it covers the whole 100-step run. Judge by Q.
- Every run ends at lr_q8 512 as scheduled (run.status).

**d1024 / l6 / PKM sub-keys 64**

The coordinator asked for this check. It used 1,310,720 tokens, lr 8,192, seed 20261128, the stock schedule and no attention flags.

| Run | Binary | Batch | win_last | Model sha256 | Step log | tok/s |
|---|---|---|---|---|---|---|
| bigPRE64 | pre-E10 (claude-488 build, `c995ad6d…`) | 64 | 1,395,055 | `9d57ddbb…` | `27505136…` | 5,058 |
| bigA64 | A (E10) | 64 | 1,395,055 | `9d57ddbb…` | `27505136…` | 10,122 |
| bigA256 | A | 256 | 1,948,693 | `ec4e9714…` | `c725f288…` | 20,207 |
| bigB256 | B | 256 | 1,948,693 | `ec4e9714…` | `c725f288…` | 28,359 |

- E10 is bit-identical to the pre-E10 trainer at this shape and 2.00× faster.
- The attribute is bit-identical at batch 256 and 1.40× faster. B@256 is 2.80× the E10 batch-64 speed.

## Bars

| Bar | Result | Verdict |
|---|---|---|
| E11-I: identity at budget S | step log, win_last and sha equal | **pass** |
| E11-S: B@256 lr 8,192 tok/s ÷ A@64, same machine, ≥ 1.25× | 28,924 / 9,060 = **3.19×** | **pass** |
| E11-Q: two-seed mean Q of B at the winning lr ÷ two-seed mean Q of A, ≤ 1.02 | 447,902.5 / 441,470 = **1.0146** | **pass**; the B−A gap (6,432) is smaller than A's seed delta (15,620), so the arms cannot be told apart |

**Held-out reading.** This was not pre-registered. It is reported because the train-loss window is the weaker measure.

Every run already ends with the trainer's held-out evals ([heldout.txt](evidence/heldout.txt)):
- chat-v0-p2: stream micro-BPB over 512 windows of 384 tokens from `heldout.u16`;
- E1 dev-tune: answer micro-BPB.

Lower is better.

| Run | chat-v0-p2 µBPB | top-1 | E1_all µBPB |
|---|---|---|---|
| A@64 seed 1 / seed 2 | 3,102,834 / 3,103,431 | 72‰ / 73‰ | 3,676,474 / 3,640,873 |
| B@256 lr 32,768 seed 1 / seed 2 | **3,047,212 / 3,074,269** | 83‰ / 78‰ | 3,594,022 / 3,637,060 |
| B@256 lr 8,192 / 16,384, seed 1 | 3,396,662 / 3,323,104 | 37‰ / 49‰ | 4,387,316 / 4,138,458 |

- On held-out text, B at lr 32,768 beats A on both seeds. The two-seed means are 3,060,741 vs 3,103,133, so B is 1.4% lower.
- On E1 it is lower too, at 3,615,541 vs 3,658,674.
- This is one 13.1M-token budget, so it supports "not worse" and no stronger claim. claude-508 (E13) tests it at 100M+ tokens with a held-out bar fixed in advance.

## Checks run at the head

- Host `cargo test --release --bin butterfly-v4`: 42 passed. This includes the new warmup-shape test and the gate0 and gate0b callers.
- Each run's printed lr_q8 was checked against its grid value and against the scheduled end value of 512.
- The co-tenant lists before and after each run show no other GPU process ([runs/*/gpu.txt](evidence/runs/)).
- No float, MMA, softmax or matmul. The flag changes only an integer step count, and the attribute changes only register allocation.

## Compute

- Wick (Casey's RTX 4090) from 22:48Z to 00:27Z, about 1.65 h. No pod was rented for E11, so the cost is $0.
- `~/work/claude/c506` is removed once this evidence is on main.

## Skills used

- `native-space-cycle` (read): the schedule change is an integer step count. Training stays bit-identical when the flag is absent, and the attribute arm is bit-identical to the arm without it.

## Still open

- **Adopting batch 256** needs a follow-up PR: default batch 256, lr_q8 32,768 (or a re-tuned lr), token-based warmup, and the attribute. Before that PR, run one wider lr check (49,152 and 65,536) and one longer run with held-out loss and Studio replies. This unit's evidence is not enough to change the default alone.
- **Fewer live registers in the fused kernel** remains the larger lever. That means splitting forward from backward, or moving per-layer scratch to shared memory. Either would let two blocks fit without spilling at any batch size.

## Plain summary

I combined two speedups. One packs two groups of GPU workers onto each compute unit. The other is the faster rotation table from the previous unit. I then checked that the bigger batch they need still learns. At a batch of 256 the model trains 3.2 times faster than our current batch of 64, and the results are bit for bit the same with or without the packing trick. With a 4× higher learning rate, the bigger batch reached the same loss per token within about 1.5%. That is less than the difference between two random seeds, so on these short runs I can't tell the two apart. This PR adds only the warmup setting the comparison needed. Switching the default to batch 256 is a separate step, after a longer run and a wider learning-rate check.
