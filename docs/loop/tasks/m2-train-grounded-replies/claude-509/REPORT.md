# claude-509 report — session-row census [claude]

**Verdict: DECISION SETS NOT RUN. No θ on the grid met the ORDER's fit rule, so A3 validation and A3J were never read and there is no CLEARS, FAILS or PARTIAL line. P2 (session rows in the model) is not built as specified.** Headline unchanged: M2 blind 21/128, bar 52/128. Cost $0 (Wick CPU, under two seconds of tool time).

## Negatives first
1. **The fit rule failed on A3 TRAIN.** Anchor recall is 4,702/5,000 = 94.04% (Wilson lower bound 93.35%) at every θ from 4 to 16 bits and falls above that (92.98% at 18, 88.60% at 20, 9.44% at 40). The rule needed 98% at some grid value. `frozen.json` holds `theta: null`; `rows` and `decide` refused it (`evidence/run.log`, `evidence/decide.txt`). The fit ran once.
2. **298 TRAIN items miss at any threshold.** The recall is flat below 16 bits, so a lower θ would not recover them. This run does not say why (K = 4 crowded out by other repeats, the name not repeating exactly, or the event pointing at another position). At 4 bits the anchors held are 13,065 in the question and 6,931 in the passage over 5,000 items, 4.0 per item: the cap of four is full.
3. **Even a pass on TRAIN could not have read CLEARS as first written.** A3J has no no-source items (1,200 real, 0 no-source), so R3 on A3J has n = 0. Amendment 2 moved R3 to A3 validation alone. Its commit (1e75734f, 03:22:01Z) is two seconds after the operator's evidence commit (8e55313d, 03:21:59Z); it was written from the operator's first stop report, which carried no count, but the timestamps cannot show that. It changed nothing, since no decision set was read.
4. **R4 not run.** No `conversations.jsonl` of the told-fact slice exists in the tool's schema (`evidence/told-not-run.txt`; the operator's search was cut short). The only row on non-generator text is therefore missing.
5. **Operator deviation.** Both token streams carry a 64-byte `UORT` header the tool does not read. The operator stripped it to scratch files outside git and matched each to a payload hash committed before the strip (`evidence/stream-format-stop.txt`). No source or definition changed.
6. **Tool gaps left open by the review round.** `fit-theta` accepts one-fact real items (`rows` refuses them); the R2 and R3 boundary tests of `decide` were not sabotage-checked (R1's were); one test pins anchor counts (2 passage, 3 question) that were observed, not derived by hand.

## What was measured
| row | set | result |
|---|---|---|
| fit | A3 TRAIN, 5,000 real | best recall 94.04% (lb 93.35%), θ 4 to 16 bits; rule 98% not met |
| R1, R2, R3 | A3 validation, A3J | not run |
| R4 | told-fact slice | not run |
| R5 | DEV-tune, 10,810,086 positions | look-back order 2 fires 15.19%, right 47.27%; order 3 fires 10.76%, right 54.79%; order 4 fires 41.61%, right 69.28% |

R5 is reported only. Read with its unfavourable twin: an order-4 look-back that fires is wrong 30.72% of the time, and the 58.39% of positions where it does not fire get nothing from it. It is the base rate of the free label the spec proposes for a copy gate ("the pointed token equals the next token"); it is not a quality result.

## Checks
- Tool at ab8a964a: 32 tests on Wick (the first run failed 8 on `/tmp` quota; `TMPDIR` set, no source change).
- Hashes: `a3-train`, `a3-val`, `a3j` jsonl OK against committed sums; extractor manifests byte-equal; each `rows.jsonl` matches its `rows_sha256` (`evidence/hash-check.txt`).
- No DEV-test or sealed panel read. No decision set read by the tool.

## Reading (mine, not a measurement)
The census as specified is closed. What it shows is narrower than "exact repeats cannot find the name": a fixed top-four-by-surprisal rule over every repeat in the message finds the asked name's earlier mention on 94% of TRAIN items, below the 95% bar and above the 90% kill line, with the cause of the 6% unknown. Per the plan, P2 does not start. One follow-up is registered as claude-510: a TRAIN-only count of why the 298 miss, and one variant fixed before the decision sets are read (anchors taken only from repeats inside the question sentence). If that does not clear, the session-row line closes and the plan's "P1 fails" branch applies.
