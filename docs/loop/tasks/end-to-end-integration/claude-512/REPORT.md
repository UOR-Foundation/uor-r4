# REPORT: end-to-end-integration, claude-512 (workstream E, unit E13: batch 256 vs batch 64 with both tuned): **KILL, PRE-REGISTERED.** With each batch size at its own best lr, batch 256 is 32.7% worse than batch 64 on the E1 dev-tune split (3,215,394 vs 2,423,902 µBPB), against a kill line of 5%. The long run was not spent, and E11's pass is superseded.

## What did not work, first

- **Batch 256 loses at equal tokens once the baseline is tuned.** At 13.1M tokens each, B@256 at its best lr (65,536) ends at E1 3,215,394 and held-out chat-v0-p2 2,779,539. A@64 at its best (65,536) ends at 2,423,902 and 2,200,076. The ratios are 1.327 and 1.263. B is behind at every stage, not only at the end.
- **E11's pass compared against an untuned baseline.** claude-506 ran batch 64 at lr 8,192 only. In this pre-pass, batch 64 at lr 8,192 scores 3,581,370; at lr 65,536 it scores 2,423,902, which is 32.3% lower. E11's "same loss per token" held against a baseline that was 8× below its own optimum. E11's REPORT stays as written; this report supersedes its quality conclusion.
- **Batch 64's best lr is still at the edge of its grid.** The grid was 8,192, 16,384, 32,768, and then one doubling to 65,536 under the edge rule. 65,536 is best, so the optimum may lie higher. This cannot change the kill: A's best can only fall, which widens the gap.
- **This is one seed at 13.1M tokens.** The kill line is a pre-registered threshold on one seed per point. A gap of 32.7% is far above the seed-to-seed differences in E11 (held-out chat-v0-p2 under 1% for both arms), so the conclusion does not need a second seed, but it does not say what happens at 100M tokens. It says only that the case for batch 256 as a default has not been made.
- **The consumed tokens were not tabulated.** The ORDER's E13-R check on consumed tokens belongs to Phase M, which did not run.

## What changed

- Nothing in code. This unit adds this ORDER, this REPORT and [evidence/](evidence/). The two-block attribute (`__launch_bounds__(256, 2)`) is not merged: it loses 3% at batch 64 (claude-503), and batch 256 is no longer the target.
- The ORDER was written before any run and amended at 2026-12-06T03:04:55Z with the coordinator's kill rule (see its last section).

## Measurements

Phase P as pre-registered: d512, l10, 13,107,200 tokens, 4 stages, `--warmup-tokens 819200`, seed 20261128. Selection metric: E1 dev-tune `all_answer` µBPB at the final stage (lower is better). tok/s is within a machine only.

| Arm | lr_q8 | E1 µBPB | chat-v0-p2 µBPB | top-1 ‰ | tok/s | Host | Model sha (first 16) |
|---|---|---|---|---|---|---|---|
| A@64 | 8,192 | 3,581,370 | 3,060,344 | 76 | 9,121 | pod | `e39ed6e05982a04d` |
| A@64 | 16,384 | 3,012,071 | 2,654,871 | 133 | 9,101 | pod | `af85b22ee1f7fc4d` |
| A@64 | 32,768 | 2,651,084 | 2,375,817 | 185 | 9,106 | pod | `b8276cd7e209a927` |
| A@64 | 65,536 | **2,423,902** | 2,200,076 | 225 | 9,132 | pod | `1e03874cdd337ac5` |
| B@256 | 16,384 | 4,141,135 | 3,319,294 | 48 | 28,995 | Wick | `c4407aad00390aa5` |
| B@256 | 32,768 | 3,617,314 | 3,056,738 | 84 | 28,922 | Wick | `009fd1c58d9903de` |
| B@256 | 65,536 | **3,215,394** | 2,779,539 | 115 | 28,897 | Wick | `be65dd9d8fab5e43` |
| B@256 | 131,072 | 3,481,318 | 2,967,214 | 95 | 28,896 | Wick | `67ccb09c50e90fea` |

- B@256 at lr 32,768 also ran on the pod: the model sha is `009fd1c58d9903de`, identical to Wick's. The trainer is cross-host bit-identical (nvcc 13.1 on Wick, 12.8 on the pod).
- B's optimum is interior (131,072 is worse than 65,536). A's is at the edge.
- Per-stage values for every run are in [run-0.status and run-1.status](evidence/pod/) and [the Wick status](evidence/wick/run-0.status).
- A@64 at lr 65,536 versus B@256 at lr 65,536 is a like-for-like comparison at the same lr: 2,423,902 vs 3,215,394.

## Kill rule

| Check | Value | Verdict |
|---|---|---|
| tuned B ÷ tuned A on E1 dev-tune, kill if > 1.05 | 3,215,394 ÷ 2,423,902 = **1.327** | **KILL** |
| held-out chat-v0-p2, same ratio (reported, not the rule) | 2,779,539 ÷ 2,200,076 = 1.263 | agrees |

## Checks run at the head

- Every table value was copied from the status files in evidence/ (`run-0.status`, `run-1.status`, and the Wick status), not retyped from memory.
- Every run printed `rc=0` and `givens_table_stale=0`.
- The co-tenant GPU lists are in [evidence/*/runs/*/gpu.txt](evidence/pod/runs/).
- No code changed, so there is no test to run. No float, softmax or matmul was introduced.

## Compute

- Pod `vast-64320168` (2 × RTX 4090, $1.044/h), up about 00:35Z to 03:35Z: about **$3.2**. It idled from 01:37Z to 03:04Z because the local watchers died with an earlier session; that was about $1.5 of the total.
- Wick's RTX 4090: the four B runs, $0.
- The pod is deleted, and its results were copied off first (evidence/pod). The model files stayed on the pod; they are not evidence for any claim here.
- `~/work/claude/c508` on Wick (the folder name predates the renumbering) is removed after this merges.

## Skills used

- `native-space-cycle` (read): no code changed; the trainer is integer-only and cross-host bit-identical, which the same-sha check re-confirms.

## Still open

- **The batch-64 lr recipe.** The best lr at batch 64 is at or above 65,536 on a 13.1M-token run. This is short-run evidence for a recipe finding, not a default change. The next step is a longer run at 65,536 and 131,072 with held-out scoring. It is owned by the recipe line, not this unit.
- **E14:** fill the GPU at batch 64 without changing the recipe, by parallelism inside a sequence. It is the next efficiency unit, behind this one.

## Plain summary

I tested whether training with a larger batch (256 instead of 64) could replace our current batch size, to use the GPU better. The earlier test said yes, but it compared against a batch-64 run with a very low learning rate. When I gave both batch sizes their own best learning rate, batch 64 won by a wide margin: its loss was a third lower at the same number of tokens. So I stopped the planned long run instead of spending hours on a losing line, and I took the rented GPU down. The finding that matters is that our batch-64 default learning rate is about 8 times too low. That is worth a longer test.
