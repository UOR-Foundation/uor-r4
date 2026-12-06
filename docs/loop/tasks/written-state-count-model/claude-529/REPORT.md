# REPORT: written-state-count-model, claude-529 (a copy read on text against the count tables) [claude]

Failures and limits come first; the reading of the ORDER's bars is in "Result" (BUILD and READ ADDS are met as written). Run once on 6 Dec 2026 (20:53 to 20:55 UTC), Wick CPU, $0. All numbers are integer micro-bits per byte on DEV-tune (2,670 records, 10,807,417 targets) from `claude500-q0 tally`, lower is better. A tape is one probability per target, saved from a model. A paired band is the scorer's 95% range (1,000 resamples of whole records) for the difference between two tapes. A bucket is a group of targets with similar match length, distance, score and lead; each bucket gets one mixing weight.

## What this does not show (first)
1. **Give the table the same read and the table still wins.** The three-token table with the same copy votes scores 1,733,805; the rows model with them scores 1,763,600. The rows model stays behind by 29,795 (it was behind by 76,250 without the read). The BUILD bar compares the rows model with the read against the table without it, and is met in that form only. "Beat count tables on text" is not shown when both sides can copy.
2. **It is not a model.** The copy vote is mixed into a finished model's tape outside the model, with weights fitted on DEV-tune halves. No trainer or decoder contains the read. No reply was generated. Rung 2 is not passed by this unit, and rung 3 (coherent answers) is untouched.
3. **The trained read alone is worse than exact matching.** D alone on the rows model: 1,870,333; exact match E alone: 1,813,685. D proposes the right token slightly more often (49.5% of all targets against 47.9%) but its score is a poorer guide to when it is right than the match length is. Inside ED, training adds 38,200 over the untrained read.
4. **All three of my registered predictions missed.** E on the rows model: predicted 60,000 to 160,000, measured 484,572. ED over E: predicted 5,000 to 30,000, measured 50,085. ED over ED with D0: predicted under 10,000, measured 38,200. The text repeats itself far more than I assumed, so part of what looks like a strong read is a weak base: neither base sees more than four tokens back.
5. **Why the records repeat was not examined.** The control swaps in the previous record's text, which shows the gain needs the record's own text. It does not tell apart useful recall from boilerplate repeated inside a record (templates, restated instructions). Records average about 4,000 tokens. No such check was run.
6. **The bases are flattered on this set.** By claude-500's mask, 1,125 of the 2,670 records (42%) contain a 64-token window also found in the training streams. On the other 1,545 the rows model alone scores 2,704,675, not 2,298,257.
7. **Cost is not laptop-shaped yet.** D scores every earlier token of the record: up to 4,096 dots of 128 8-bit numbers per token. E as written rescans the context. Neither was built for speed, and no constant-cost address was tested.
8. **Still 73% short of the bound.** A perfect read with a perfect gate would gain 1,976,374 on the rows model at 4,096; the best arm gains 534,657 (27%).
9. One seed, one training of the frozen read (lock-free, so not bit-reproducible; the file hash is recorded). Records average about 4,000 tokens; nothing here says what happens in short conversations.
10. A copying slip in the run log was caught before this report: the band of the rows model with ED at 64 back against T3 had been repeated from the 512 row; the file's value is -98,092 to -80,038. That row is not used by any bar.
11. The best of three arms is taken for BUILD; all three are in the table. The mixing weights are fitted on halves of the same set that is scored (each half scored with the other half's weights).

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

Not pre-registered, from the scorer's standing clean-record block (the 1,545 records with no 64-token window found in the training streams, claude-500's mask): rows model 2,704,675, with ED 2,132,670 (gain 572,005); T3 alone 2,644,411. The gain is no smaller on records that do not overlap training text. T3 with ED on this subset was scored (2,111,810) and is again ahead of the rows model with ED.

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
- On this text a read that reaches 4,096 tokens back is worth about half a bit per byte to a model that sees four tokens: 534,657, seven times the 76,250 gap between the rows model and the three-token table. Reach matters: 64 back gives 165,350.
- The reads overlap, so the gain cannot be split between them: E alone gets 91% of ED's gain, D alone 80%, the untrained D0 alone 54%. D alone is worse than E alone; inside ED training adds 38,200.
- By the ORDER the next ORDER builds the read into the trainer. The coordinator (21:01Z) added a first stage that the ORDER did not earn by itself: the read in the integer CPU decoder, scored in-model, with the eight everyday prompts decoded. For that stage the mixing weights must be fitted on text outside DEV-tune (held-out stream records), or reproducing this number would be circular.

## Lessons
- State the base's reach beside any copy gain: a gain over a four-token model is not a gain over a model with real context.
- A bar "A+B beats A" needs "A+untrained B" beside it; the red team caught this before the run.
