# REPORT: written-state-count-model, claude-529 (a copy read on text against the count tables) [claude]

Verdict by the ORDER's bars: **BUILD met, READ ADDS met.** Run once on 6 Dec 2026 (20:53 to 20:55 UTC), Wick CPU, $0. All numbers are integer micro-bits per byte on DEV-tune (2,670 records, 10,807,417 targets) from `claude500-q0 tally`, lower is better; bands are the scorer's record bootstrap (2.5th and 97.5th of 1,000).

## What this does not show (first)
1. **It is not a model.** The copy vote is mixed into a finished model's tape outside the model, with weights fitted on DEV-tune halves. No trainer or decoder contains the read. No reply was generated. Rung 2 is not passed by this unit, and rung 3 (coherent answers) is untouched.
2. **The trained read alone is worse than exact matching.** D alone on the rows model: 1,870,333; exact match E alone: 1,813,685. D proposes the right token slightly more often (49.5% of all targets against 47.9%) but its score is a poorer guide to when it is right than the match length is. The trained read earns bits only next to exact matching.
3. **My predictions were wrong by a factor of three or more.** I predicted 60,000 to 160,000 for E on the rows model; it is 484,572. I predicted under 10,000 for the trained read over the untrained one inside ED; it is 38,200. I predicted under 40,000 from widening the window from 64 to 4,096; it is 369,307. The text repeats itself far more than I assumed, so part of what looks like a strong read is a weak base: neither base model sees more than four tokens back.
4. **Cost is not laptop-shaped yet.** D scores every earlier token of the record: up to 4,096 dots of 128 8-bit numbers per token. E as written rescans the context. Neither was built for speed, and no constant-cost address was tested.
5. **Still 73% short of the bound.** A perfect read with a perfect gate would gain 1,976,374 on the rows model at 4,096; the best arm gains 534,657 (27%).
6. One seed, one training of the frozen read (lock-free, so not bit-reproducible; the file hash is recorded). Records average about 4,000 tokens; nothing here says what happens in short conversations.
7. A copying slip in the run log (one pair of band values repeated from the neighbouring row) was caught and corrected against the file before this report; the corrected value is used.

## Result
Rows model Z22 alone: 2,298,257. Three-token table T3 alone: 2,222,007.

| Rows model plus | 64 back | 512 back | 4,096 back | gain at 4,096 |
|---|---|---|---|---|
| E, exact match | 2,161,027 | 1,995,491 | 1,813,685 | 484,572 |
| D, trained dot read | 2,150,856 | 2,003,853 | 1,870,333 | 427,924 |
| ED, both | 2,132,907 | 1,950,554 | **1,763,600** | 534,657 |
| D0, the same read untrained | | | 2,008,481 | 289,776 |
| ED with D0 | | | 1,801,800 | 496,457 |

| Three-token table plus | 64 back | 512 back | 4,096 back | gain at 4,096 |
|---|---|---|---|---|
| E | 2,093,336 | 1,941,839 | 1,777,722 | 444,285 |
| D | 2,085,027 | 1,953,518 | 1,837,299 | 384,708 |
| ED | 2,067,333 | 1,901,885 | 1,733,805 | 488,202 |

Bars, window 4,096, rows model:
- **BUILD** (rows model plus the best arm below T3, paired band below zero): 1,763,600 against 2,222,007; paired band -471,613 to -445,164. **Met.**
- **READ ADDS** (ED better by 5,000 or more than both E and ED made with D0): against E, band -50,830 to -49,385; against ED with D0, band -38,838 to -37,577. **Met.**
- **KILL** (best arm gains under 20,000): not met; the gain is 534,657.
- Foreign-context control (candidates from another record): 2,288,249, a gain of 10,008, which is 1.9% of the real gain. Under the 10% line, so nothing is added back.

On the 1,545 records with no window found in the training streams: rows model 2,704,675, with ED 2,132,670 (gain 572,005); T3 alone 2,644,411. The gain is not carried by records that overlap training text.

Copy rates at 4,096 back (share of targets where the vote is the true token):

| Nearest earlier occurrence of the true token | Targets | E right | D right |
|---|---|---|---|
| 1 to 64 back | 5,485,434 | 59.9% | 61.5% |
| 65 to 512 back | 2,991,562 | 48.0% | 50.4% |
| 513 to 4,096 back | 1,181,047 | 38.2% | 40.0% |
| not in the record so far | 1,149,374 | 0 | 0 |

The fitted weights behave as the basis note says: in the bucket with a match of 17 tokens or more, top score, top lead and both reads agreeing (161,320 targets in one half), the vote is right 98.9% of the time and the weight is 496/512; with no match and a low score the weight is 8/512.

## Controls and checks
- Scorer gate before any mixed tape: T3 2,222,007 and Z22 2,298,257, equal to claude-506 and claude-521.
- Every input hash matched (list in AMENDMENTS.md and below). Frozen read `dev2.read` `3b42ee52…`; untrained 128-wide read `d0w128.read` `d8e97fdb…`, held-out copy rate 32.82% equal to dev2's start.
- Tool: 6 tests, among them `true_token_never_reaches_a_vote` (fails when the target's own position is let in as a candidate). Fresh-context red team before any run; its blocker (ED could beat E with no training at all) is why the bar includes ED with D0.
- The tool's own float totals agree with the integer scorer to about 60 micro-BPB on the tapes compared (the base tapes and the 4,096 tapes).

## Deviations
- Scorer binary: claude-500's `fa0f32b4…` in place of claude-506's rebuild, which is gone from Wick (amendment 1, before the run, with the gate above).
- D0 for the bar is a 128-wide untrained read written after amendment 1 (stated there).
- Development used all three trainings; the frozen one is 128 wide.

## Evidence (on Wick, not in git)
`/mnt/plexpool/uor-r4-archive/c529/`: `rec/`, `d0/`, `foreign/` (18 tapes each and the tool's `eval*.jsonl`: sha256 `f353fe8a…`, `e37ce2a5…`, `2295e477…`), `tally/` (23 scorer files), `tally-T3.json`, `tally-Z22.json`. Tapes: `rec/Z22+ED@4096.u64` `7e91fa79…`, `rec/Z22+E@4096.u64` `8c167472…`, `rec/Z22+D@4096.u64` `4c69fbb4…`, `d0/Z22+ED@4096.u64` `93c21075…`. Reads and logs: `~/work/claude/c529/`. Tool binary `5397351f…` built at `f73b0be7`.

## What it means for the program [my reading]
- On this text a read that reaches 4,096 tokens back is worth about half a bit per byte to a model that sees four tokens, six times the gap between the rows model and the three-token table. Reach matters: 64 back gives 165,350, 4,096 gives 534,657.
- Most of it comes from exact addresses (computed, no training). The trained dot read adds 38,000 to 50,000 on top.
- By the ORDER the next unit builds the read into the model: exact-match votes and the trained dot read, with the counted weight table as the gate. Per the coordinator's note of 20:37Z it is the in-model build, not another pre-test.

## Lessons
- State the base's reach beside any copy gain: a gain over a four-token model is not a gain over a model with real context.
- A bar "A+B beats A" needs "A+untrained B" beside it; the red team caught this before the run.
