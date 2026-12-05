# Smoke-pair profiles (claude-485, Wick RTX 4090, 2026-12-04)

20 steps per arm at batch 64, `seq_len` 512, the run's own flags (`smoke.sh`), GPU otherwise idle (4 MiB used, no other processes).

| Arm | Peak GPU memory | tok/s at step 20 | step-1 loss (q15) | stage-0 chat-v0-p2 / E1_all (micro-bpb) |
|---|---|---|---|---|
| A (attention at 2/4/6/8) | 8,390 MiB | 4,982 | 1,907,019 | 4,338,391 / 6,043,459 |
| C (attention off) | 6,182 MiB | 6,178 | 1,907,019 | 4,338,391 / 6,043,459 |

- Batch rule: A's peak fits Wick's free memory (24,560 MiB) minus 2 GiB, so both arms run at batch 64.
- Rule 2 (step 0): equal step-1 losses and equal untrained held-out evals.
- Switch-on check, A's step 1 (lr_q8 896 in the 20-step profile): |Δg| = 1 in all four layers, with 219, 206, 222 and 230 of 512 entries nonzero. The full run repeats it at lr_q8 550 and stops if every layer's step-1 Δg is 0.
- A's rate includes ten full model downloads for the Δg log (steps 1–10).
- Estimates for 1,000 steps (32.8M tokens): A about 1.8 h, C about 1.5 h; the health check is at 2× these.
