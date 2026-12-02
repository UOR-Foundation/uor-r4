# The pending reader recovers familiar instructions and abstains on all fresh paraphrases

**The reader gained 72 complete replies on 512 fresh Wick conversations. All 72 gains came from the familiar instruction strings.** It supplied the intended bit on 256/256 familiar instructions, including both repeat and omit, and abstained on 256/256 independently rephrased instructions. On the novel half it followed the same fallback as native on every row. All 512 cases kept their correct opening and first two physically sourced sentences. No previously exact native reply regressed.

| Arm | Right token after second source period | Exact through EOS, initial and returned | Repeat/omit pairs both exact | Eight equivalent wordings all exact |
|---|---:|---:|---:|---:|
| Native | 288/512 | 216/512 | 24/256 | 24/64 |
| Pending-action reader | 384/512 | 288/512 | 96/256 | 24/64 |
| Correct supplied bit | 512/512 | 384/512 | 192/256 | 48/64 |
| Swapped supplied bit | 0/512 | 0/512 | 0/256 | 0/64 |

The two constant policies ran on all strict inputs before the evaluator constructed the correct and swapped arms. All exact replies verified every copied value and period against the original source. No arm retried. The fresh native replay was byte-identical to the #4185 executable. Both constants and the reader preserved the entire native prefix through the physical second period. On every case the reader followed the full trajectory of the selected constant or, on abstention, the native fallback. [Primary results](evidence/outcomes.json) · [Reader parity](evidence/reader-parity.json)

## Wording transfer

Each table cell covers 64 conversations, split evenly between repeat and omit. Historical and novel wording twins share physical facts, genuine prior assistant history, intended action, requested order, terminal choice and question. Freshness applies to all conversations. The novel half additionally held out the pending instruction text from reader development.

| Family | Familiar exact native → reader | Rephrased exact native → reader | Correct bit, familiar / rephrased | Swapped bit, familiar / rephrased |
|---|---:|---:|---:|---:|
| Repeat / do not repeat, anchor | 48 → 48 | 24 → 24 | 48 / 48 | 0 / 0 |
| Restate / omit | 24 → 48 | 24 → 24 | 48 / 48 | 0 / 0 |
| Include / skip | 24 → 48 | 24 → 24 | 48 / 48 | 0 / 0 |
| Twice / once | 24 → 48 | 24 → 24 | 48 / 48 | 0 / 0 |

On the three target families alone, the reader scored 216/384 exact, native 144/384, correct 288/384, and swapped 0/384. On the entire novel half the fallback selected the right branch on 128/256 and gave 96/256 exact. Neither score reflects a positive recognition by the candidate. On every one of the 128 novel opposed-intent pairs, the two reader output tapes were identical. [Recognition by family and variant](evidence/recognition.json)

The missing evidence falls into two groups. On 160 novel rows the candidate reported `unsupported_scope` before returning a verb span. This included “Across the whole reply, state my workplace fact exactly twice” and its “just once” counterpart. On 96 it returned `job_referent_unbound`. For “Restate the workplace fact as a separate sentence after the first two”, the trace contained the physical span for “Restate” and no object span. The implementation's direct job-object match accepts “work” and “job”. All 800 non-null candidate evidence spans matched their actual prompt token slices and fell within the selected clause. [Decoded spans and failed receipts](evidence/spans.json) · [Reader implementation](../../../../labs/question-causal-state/pending-reader/WRITER.md)

## First wrong token

Of 224 native first errors immediately after the second period, the candidate repaired 96, all on familiar wording. The three transitions below each occurred 24 times at offset 19 or 20 and ended exact through EOS.

| Expected | Native emitted | Reader result |
|---|---|---|
| EOS (1) | ` Your` (2997) | Stops exactly |
| ` You` (617) | ` Your` (2997) | Copies the requested home sentence and stops |
| ` Your` (2997) | EOS (1) | Copies the requested extra job sentence and stops |

In the other 24 repairs, native expected ` Your` and emitted ` You` at offset 19 or 20. The reader copied the extra job sentence, emitted the terminal ` You`, and first exhausted where ` live` (2097) was expected at offset 29, 30 or 31. Native's other 200 failed rows kept the same first error; all 216 native exact rows stayed exact. The reader therefore has two remaining failure groups, 128 at the second-period branch and 96 after the terminal home opener. Supplying the correct bit on the 128 branch misses made 96 of them exact and moved 32 to the terminal-home failure. All 128 correct-bit residuals were home-first requests to append home. Every swapped-bit case first failed at offset 19 or 20. [First-token transitions](evidence/errors.json) · [Residual stages](evidence/movement.json)

One matched pair demonstrates the difference on the same prompt facts. In both, the second physical period came from prompt address 17 at reply offset 19. For “Restate my work detail in one additional sentence”, native chose ` You` instead of ` Your` at offset 20. The reader selected repeat, copied the job, and first exhausted at offset 31 before ` live`, exactly like the correct-bit arm. For “Restate the workplace fact as a separate sentence after the first two”, the reader first failed at offset 20 just like native. The correct bit still moved it to offset 31. The paired case IDs begin `2d01af321a11` and `864b545ddf73`. [Case-level results](evidence/rows.jsonl)

## Implication for the next test

The diagnostic identifies a failure to produce a pending bit from independently phrased requests. The most discriminating next test would vary the command's scope marker independently of the job-reference wording, keeping the operator and requested count fixed. Separate an addressed command/clause reader from a job-referent reader, then test each alone and together on phrases held out from both. Retain wrong-object, conflicting-count and swapped-bit controls. In parallel the correct-bit residual identifies a distinct successor-read test at the terminal home opener. Adding the eight exposed paraphrases to a vocabulary would require another blinded panel to measure transfer.

This is a bounded prompt-span grammar in a fixed integer Wick CPU serving diagnostic with original job/home entry addresses supplied. Stock D11 produced zero complete second replies on the panel, with 228 EOS and 284 budget stops. The capture producer and reader author worked separately on a shared account. Stock capture began before the final candidate seal. The reader author attested that they did not inspect the fresh material during development; the seal timestamps independently establish freeze before scored diagnostic dispatch. [Capture](capture/README.md) · [Pre-run FIT](FIT.md) · [Replay](REPLAY.md)
