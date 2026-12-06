# claude-522 report — six layers on the 2^22 context-row table lose to no layers at all [claude]

ORDER: `ORDER.md` in this folder, with Amendments 1 and 2, all written before the run. One run, seed 20261128, 250M tokens. Numbers are micro-BPB on DEV-tune (10,807,417 targets, c420 file sha 75c6d1ac…), bet 3's `q0` scorer, k = 0; lower is better. Differences are computed on raw bits and truncated toward zero. Bands are the paired bootstrap over 2,670 records (2.5th and 97.5th of 1,000).

Owner's stop order, 6 Dec 2026 21:36Z (Casey, through the coordinator): no model training until the read mechanism works in-model. This run had ended at 20:08Z. Nothing was trained after the order; scoring of the model already on disk was finished on CPU.

## Negatives first

1. **The six-layer model is worse than the zero-layer model at the same table size.** X22 scores 2,368,062; Z22 (claude-521, zero layers, same rows, seed, data and stage plan) scores 2,298,257. X22 minus Z22 = **+69,805** (band +66,358 to +73,230); on novel targets +74,685 (band +71,019 to +78,340). The layers cost twelve times the training time and made the score worse.
2. **X22 answers none of the eight everyday prompts (0 of 8).** The replies are printed in full under "Replies" below. Three of them (the two told-fact prompts and the near-job prompt) are the same string, and the told facts are not read back. The first attempt failed for a tooling reason (the reply client refuses files over 128 MiB, `evidence/replies/status.txt`); the replies below come from the 1 GiB build, run on CPU after the stop order.
3. **X22 is 146,055 behind the three-token count table** (band +138,847 to +153,298) built from the same 250M tokens. It is 24,182 ahead of the two-token table (band −29,976 to −18,940), where Z22 is 93,987 ahead. On novel targets X22 is 17,240 **behind** the two-token table (band +12,351 to +22,066). Against the one-token table X22 is 629,802 ahead (band −642,921 to −617,342).
4. **One seed.** The seed spread of either model at this size is unmeasured. The six-layer spread at 2^18 was 1,431, so a +69,805 difference is not plausibly seed noise, but that is an inference from another size.
5. **The decode benchmark ran on a loaded host.** The ORDER asked for the same Wick core at the same time as a repeat of Z22's bench; the pinned rerun met that and its repeats agree within 3%. But Wick was also running this lab's scoring and another lab's decoder, and a first set (Z22 34,334 and 18,588 tokens/s back to back) was unusable; it is kept in `evidence/bench/` marked as such. Read the ratio (about 13 times), not the absolute figures.
6. **The executable hash check took its fallback** (Amendment 2): the pod build's hash differs from claude-521's because the build path is embedded; kernel source and compiled-kernel hashes are equal, and GPU-against-CPU parity on the layered context-row cases at 2^22 gave 0 differences with the negative gate passing.
7. Stage checkpoints were not copied off the pod and are gone with it. The final model, logs and tapes are on Wick.

## The rule

Decision table of the ORDER (all targets, X22 minus Z22): above −5,000 is **layers optional**; −20,000 or lower with the band below zero is "layers earn their place".

**Reading: layers optional.** The difference is +69,805, far on the "lose" side of the first line. Stated plainly, in this one run (one seed, one table size, 250M tokens) the layered model is not merely no better: it is worse.

Consequence written in the ORDER: this lab proposes to the chief architect that the trunk spec treat layers as optional at this scale, with the zero-layer row model as the default base. That is a proposal about what to build on. It is not a proposal to train anything; under the owner's order no training follows from this unit.

## Numbers

| model | layers | rows per length | all targets | novel |
|---|---|---|---|---|
| X22 (this unit) | 6 | 2^22 | 2,368,062 | 2,623,302 |
| Z22 (claude-521) | 0 | 2^22 | 2,298,257 | 2,548,616 |
| X (claude-508) | 6 | 2^18 | 2,414,484 | 2,663,565 |
| Z18 (claude-521) | 0 | 2^18 | 2,413,474 | 2,661,026 |
| two-token table, same tokens | | | 2,392,245 | 2,606,061 |
| three-token table, same tokens | | | 2,222,007 | 2,465,344 |

- What sixteen times the rows gives: with layers, X22 minus X = −46,421 (band −47,587 to −45,317); without layers, Z22 minus Z18 = −115,216. The layered model gets well under half of the table's gain.
- Stage plan equal to X's (70,333 / 71,328 / 35,008 dialogues; 99,660,800 / 99,660,800 / 49,699,840 tokens seen). Config hash with the layer, size and artifact fields removed is equal for X, Z22 and X22 (96c1ea80…, `evidence/config-hash.txt`).
- Checks before the run: throwaway exit 0, loss 1,108,130 to 377,448 over 227 steps, table non-zero, peak 28,527 of 32,607 MiB, about 38,300 tokens/s (`evidence/throwaway.txt`); cost notice sent to the coordinator before the run (expected $3 to $6).
- Non-zero rows after training: 3,397,101 / 4,194,301 / 4,194,304 of 4,194,304 per length.

### By class (Amendment 1), three-token windows

X22 minus Z22 inside each class; each entry is the difference of the two models' in-class scores as the split tool prints them.

Classes computed for the 2^22 table:

| class | targets | X22 | Z22 | X22 − Z22 |
|---|---|---|---|---|
| window owns 90% or more of its rows | 5,297,550 | 2,014,226 | 2,006,317 | +7,909 |
| 50% to under 90% | 1,875,655 | 2,506,796 | 2,375,134 | +131,662 |
| 10% to under 50% | 1,500,810 | 2,624,341 | 2,480,444 | +143,897 |
| under 10% | 1,027,912 | 2,710,664 | 2,615,523 | +95,141 |
| window absent from training | 1,100,150 | 2,841,624 | 2,750,607 | +91,017 |

Classes computed for the 2^18 table (claude-520's pooled classes), same two models:

| class | targets | X22 | Z22 | X22 − Z22 |
|---|---|---|---|---|
| 90% or more | 2,247,082 | 1,632,530 | 1,707,664 | −75,134 |
| 50% to under 90% | 1,928,481 | 2,140,341 | 2,106,773 | +33,568 |
| 10% to under 50% | 2,027,278 | 2,405,192 | 2,308,720 | +96,472 |
| under 10% | 3,499,086 | 2,638,725 | 2,505,399 | +133,326 |

- The line the chief architect asked for: on windows owning 90% or more of their 2^22 rows the layers are 7,909 **behind**; claude-521 had the layers 64,960 **ahead** on the 90% class at 2^18. The question claude-522 was run for ("does the layers' gain where contexts own their rows survive once crowding is gone") has the answer no on the 2^22 classes.
- The unfavourable twin of that sentence: on the 2,247,082 targets whose window owned 90% of its rows even in the small table (a class defined by row share at 2^18, not by a frequency count), X22 is still 75,134 ahead of Z22. So X22 is ahead on that class and behind on every other class of either table, by more in total. This report does not say why; it has one seed and no test that separates causes.
- On targets whose three-token window is absent from training, X22 is 91,017 worse than Z22.

## Costs

| | X22 | Z22 |
|---|---|---|
| parameters | 388,350,464 | 385,965,056 |
| file bytes | 776,709,188 | 771,938,372 |
| peak GPU memory, MiB | 28,527 | 22,224 |
| training tokens/s | 39,221 / 39,379 / 39,744 by stage | about 475,000 |
| CPU decode tokens/s (loaded host, see negative 5) | 2,125 and 2,153 | 27,892 and 28,854 |
| cold open, ms | 2,891 and 2,086 | 2,670 and 1,950 |
| replay differences | 0 | 0 |

Run wall time 6,659 s. Pod vast-64432001 (one RTX 5090, $1.056/h), destroyed 20:08Z, about $3.12; expected $3 to $6, stop line $20.

## Replies (saved X22, reply client, 48 new tokens, printed in full)

- 01-hello: ` **Translation:**  ⏎**MR. For your CAC, IIL — **18** — **18`
- 02-arith: ` \[⏎\boxed{⏎\begin{gathered}⏎\text{Let }A=\frac{\pi}{3}\right).⏎\]`
- 03-qa: ` The center of the second intersection of the two-digit number \(\triangle ABC\).⏎⏎\[⏎\frac{\p`
- 04-told-one-turn: ` **Spring Boot – Edition** — **18** — **18** — **18*`
- 05-told-three-turns: ` **Spring Boot – Edition** — **18** — **18** — **18*`
- 06-rust: ` \[⏎\boxed{⏎\begin{gathered}⏎\text{Let }A=\frac{\sqrt3}{2}\right).`
- 07-story: ` **Title:** The Systems |⏎| **Clip** — **18** — **18** `
- c1-near-job: ` **Spring Boot – Edition** — **18** — **18** — **18*`

(⏎ marks a line break in the reply.) None is an answer. Files: `evidence/replies/X22/`.

## What this does not show

- Nothing about layers at larger budgets, other depths or widths, attention, or the read. One recipe, one seed, 250M tokens.
- Nothing about reply quality. No model on this line produces a working reply, with or without layers, at either table size. The score that moved is a next-token score against count tables, and the best model here is still 76,250 behind a three-token count table.

## Evidence

`evidence/` in this folder: `scoring/` (tally, scale), `paired/` (X22 against Z22 and X), `split/` (both class sets), `runs/` (train log, report, parity and negative gate, throwaway), `costs.txt`, `bench/`, `config-hash.txt`, `nonzero-rows.txt`, `build.txt`, `pod.txt`, `model-sha256.txt`, `tape-sha256.txt`, `replies/status.txt` (the eight failed first attempts), `replies/X22/` (the replies). Model, logs and tapes: Wick `/mnt/plexpool/uor-r4-archive/c522/`. No model, tape or binary is committed.
