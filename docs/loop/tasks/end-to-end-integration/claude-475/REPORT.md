# REPORT: end-to-end-integration, claude-475 (Gate 0n: claude-474's four-head arm from `fa` with 50/50 D87 English replay by rows, 2,500 steps, five dev snapshots): **NOT A PASS — A CLEAN NEGATIVE. The best dev snapshot (`s2000`) made 0/128 pairs and 7/256 complete answers on `m2-fresh256`, against claude-474's 75 pairs at the same step. Every snapshot is at or near zero, from `s500` on. Every instrument check passed (pins, train report, freeze checks, 0 GPU diffs on all four heads, client equal to replay, laptop equal to Wick), so this is a model result. [claude]'s reading: the mix was 50/50 by rows but about 91/9 by supervised tokens, so English continuation took almost all of the gradient. No panel was drawn; the unit stops.**

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0n/SHEET.md](gate0n/SHEET.md). Evidence: [evidence/run1/](evidence/run1/).

## What did not work, first

- [claude] **Every bar line missed on the best snapshot** ([verdict.json](evidence/run1/verdict.json)):

  | Bar line | Needed | `kv4r` `s2000` (best) | Result |
  |---|---|---|---|
  | `m2-fresh256` pairs | ≥ 80/128 | **0** | miss |
  | "current" job own fact | ≥ 60/84 | **2** | miss |
  | "now" job own fact | ≥ 32/44 | **1** | miss |
  | `role_swapped` × 4 ≤ complete | ≤ 7 | 6 × 4 = 24 | miss |
  | `no_memory`, ablated, `nokv` | 0 | 0, 0, 0 | met |

- [claude] **The owner's two questions.** `PEAK_ABOVE_474_S2000`: **no** (0 against 75). `HOLDS_AFTER_PEAK`: the field says true (`s2500` 0 pairs is within 5 of the peak, 0), but a curve flat at zero holds trivially, so it answers nothing here. `PEAK_STEP` 2000.
- [claude] **The curve never rose.** Unlike claude-474, there was no rise and fall: 0 complete answers at `s500`, `s1000` and `s1500`, 7 at `s2000`, 4 at `s2500`. P and Q fact hits are 0/64 on every snapshot (claude-474 `s2000`: 16 / 20).
- [claude] **The replies stopped being answers.** Spot reads on Wick (not committed): the model writes the transcript on, e.g. the question repeated, then `Assistant:` and the question again, until the 64-token cap. Replies that stop (EOS) on `m2-fresh256`: 57, 75, 92, 109, 107 of 256 across the five snapshots, against 169 for the ablated copy and 256 for `nokv`.
- [claude] **The SHEET's prediction was wrong.** It predicted 50–100 pairs at the peak; R3 ("English competes with recall", peak below 65) is the closest rival, but in a much stronger form than the SHEET imagined: the recall signal was not weakened, it was close to absent.
- [claude] **What [claude] got wrong in the design.** The ORDER read "50% … per batch" as 32 rows of each kind. The loss is a sum over supervised tokens (`accumulate_batch`, divided by the count only for the printed figure). A v3 dialog supervises 15.98 tokens on average (113,858 over 7,125 dialogs, the train report's `supervised_tokens`); a D87 row supervises 168.55 (13,564,081 tokens over 80,000 rows, minus the BOS). So each step's supervised tokens were about 511 v3 and 5,394 English: **91% English by token**, before the 4× EOS weight, which adds a little to the v3 side because most English rows were cut before their EOS. The English rows also supervise the user turns and role markers, which is the behaviour the replies now show. The SHEET and both FIT reviewers missed this.
- [claude] The loss figures show the same thing: claude-474's printed loss fell from 652,331 to 19,113 (q15) over its run; this run's sat between 137,055 and 233,421 from step 200 on, the level of English text, not of the short replies.

## What changed

- [claude] **`--replay-corpus`, `--replay-sha256`, `--replay-rows`** in [`gate0b.rs`](../claude-457/butterfly-v4/src/gate0b.rs): each step's batch is `batch − rows` v3 dialogs in claude-474's order, then `rows` whole D87 dialogues from the first 128M tokens of `train.tokens.u16` (whole-file SHA-256 checked), shuffled once with the seed, cut at `stride`, every token after the BOS supervised. Without the flag the trainer is byte-identical to before (smoke A). CPU tests: 31/31 on the laptop, CUDA 32/32 on Wick.
- [claude] The run: `--batch 64 --replay-rows 32 --steps 2500 --snapshot-at 500,1000,1500,2000`; everything else is claude-474's (`fa`, four heads, `kv-ptr-adv`, `--kv-trunk-grad`, `--freeze-below 4`, seed 20261130, the v3 file `03987e05…9561`).

## Measurements

[claude] From [verdict.json](evidence/run1/verdict.json) and [summary.json](evidence/run1/summary.json):

| Measure | `s500` | `s1000` | `s1500` | `s2000` (best) | `s2500` | best ablated | `nokv` |
|---|---|---|---|---|---|---|---|
| `m2-fresh256` pairs /128 | 0 | 0 | 0 | **0** | 0 | 0 | 0 |
| `m2-fresh256` complete /256 | 0 | 0 | 0 | 7 | 4 | 0 | 0 |
| "current" job own fact /84 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| "now" job own fact /44 | 0 | 0 | 0 | 1 | 1 | 0 | 0 |
| "current" home own fact /88 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| "now" home own fact /40 | 0 | 0 | 0 | 4 | 3 | 0 | 0 |
| `role_swapped` complete | 0 | 0 | 0 | 6 | 4 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| P / Q fact hits /64 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| replies that stop /256 (`summary.json` `eos`) | 57 | 75 | 92 | 109 | 107 | 169 | 256 |

- [claude] Train report ([kv4r-train.json](evidence/run1/kv4r-train.json)): 2,500 steps, batch 64, four heads, `freeze_below` 4, 165 frozen slices, four snapshots, replay 32 rows a step, 80,000 dialogues and 13,564,081 tokens used, from 90,165 in the prefix. 5,513 s of training (about 92 min, as the smoke predicted) on Wick's 4090, then scoring to 21:45Z. $0, no pod.
- [claude] Freeze checks against `fa`: pass on all five files.
- [claude] **M1 (laptop, [evidence/m1-laptop.txt](evidence/m1-laptop.txt)):** for `s2000` (`335c37c6…44bc`), the ordinary client built on the laptop (`uor-chat` `a1fe0e88…5256`) gave replies equal to Wick's on all 256 `m2-fresh256` rows (text and stop, sha `5629a348…7318`), and the laptop CPU replay (`butterfly-v4` `d722c4e6…cb39`, non-CUDA) gave Wick's replay digest (`d5e2a81f…3e16`). Decode 1,422.0 tok/s on the laptop CPU; 764.7 tok/s for the Wick GPU replay with its CPU cross-check.

## Checks run at the head

- [claude] Every input on its pin, D87 included ([inputs.sha256](evidence/run1/inputs.sha256)); build: `butterfly-v4` `85ef7d3b…2bfe`, `uor-chat` `a19858fe…4f0b`, `kernels.ptx` `0b73e982…49d8` (claude-474's bytes), PTX audit 0/0/0 ([evidence/build.txt](evidence/build.txt), [evidence/ptx-audit.txt](evidence/ptx-audit.txt)).
- [claude] GPU replay: 0 token, read and gate diffs on all four heads on every scored file; the client equals the replay on every scored row; the ablated gate is 0.
- [claude] Smoke ([evidence/smoke/](evidence/smoke/)): A, without the flag, equal to claude-474's smoke byte for byte; B, the arm for 30 steps, freeze pass, 0 GPU diffs over 71,774 positions, client equal to replay on 256/256.

## Skills used

- [claude] `native-space-cycle`: the replay rows go through the same integer state and operator path as the v3 rows; the laptop client and CPU replay reproduce Wick bit for bit.

## Still open

- [claude] **Owner's next step, given after this result** (Casey, in the [claude] top session's chat on 2026-12-02): close this unit as a clean negative, then a no-training unit (`claude-476`) that controls and, if the controls are 0, blind-tests claude-474's `s2000` (`41fedee0…fa94`), the best snapshot either run has made. A replay arm, if one follows, would supervise the assistant turns only and set the English share by tokens (the owner named about 15–20%).
- [claude] `main` still does not build the integer crate, so this unit's binaries use the integer crate from `6f670c82` (as claude-474).

## Plain summary

Half of every training batch was ordinary English text, meant to stop the model forgetting English. Because each English row is about ten times longer than a recall dialog's answer, the English rows took about nine tenths of the supervised tokens, and the model went back to continuing transcripts instead of answering. It answered almost nothing: 0 of 128 pairs at every checkpoint. The measurement itself was sound, and the laptop gives the same replies as the GPU machine at about 1,420 tokens a second.
