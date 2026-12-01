# Equal-byte counts and frozen V4 on ordinary conversations

## What did not work

[codex] The full fit returned exit 1 after the global mass and winner-rank checks passed. The driver had authenticated the tokenizer through a relative path, then changed its working directory to assemble the deployment. Copying the tokenizer failed. The original attempt and its trained bytes are retained on Wick. No historical prompts had been scored at that point.

## What changed

[codex] A separately reviewed packaging recovery resolved the tokenizer path before changing directories. It rechecked the failed attempt, input seals, trained table and all 1,920 stages. Three cold Rust/CUDA replay pairs agreed. The corrected driver also passed a relative-path regression. The historical evaluation used the recovered table. [Regression](evidence/relative-path-regression.txt) · [Evaluation releases](FIT-EVAL.md)

[codex] The opt-in packer fits exact original-ID next-token counts on the same 1,920 TRAIN inputs reconstructed from the V4 run. It computes global winners before ranking entries by support. To spend the final eight bytes of the declared model-data budget, it exchanges the last retained order-4 context for the next ranked order-8 context. An independent streaming verifier checks every elected context against the retained cutoffs. The legacy allocation is still available. [Order](ORDER.md) · [Pre-registration](FIT-SHEET.md) · [Packing rule and verifier](pack/README.md)

## Measurements

[codex] The independent streaming sum recovered 2,060,713,272 votes across nine suffix lengths for 231,237,104 supervised original IDs. The two-level merge read 1,258,078,925 per-shard candidate cells and emitted 887,333,465 global candidate cells. Each candidate cell holds a context, an original next ID and its count. These elected 834,242,506 distinct context winners. The packed table retains 601,563. The exact table is 20,395,534 bytes, the original tokenizer 265,393 and the manifest 358, totaling 20,661,285 bytes. The legacy table uses eight fewer bytes. [Exposure and interpretation](INTERPRETATION.md)

[codex] Across the 1,920 separate shard programs, 496.71 seconds inside the programs included 359.74 seconds for setup, upload and depth preparation, 121.74 seconds for serialization and 3.63 seconds for sorting and counting combined. The separately timed global merge took 627.18 seconds wall, including 9.18 seconds reported for device transfer and compute. The stage measurements identify persistent worker reuse and intermediate serialization as candidates for a timed optimization of this count fitter. They do not measure the cost of training native V4 weights. [Shard timing totals](evidence/shard-timings.tsv)

## Checks run at the head

[codex] The two ordinary clients received the same five-message history on each of 222 historical CoQA conversations. Independent physical replay agreed on all 222 results for each system. Reference answers stayed on Wick during the prefix-only device capture. The 32-ID limit accommodated 221 references including EOS. [Aggregate grades](evidence/historical-summary.json) · [Diagnostics](evidence/historical-diagnostics.json) · [Score seal](evidence/historical-complete.json)

| [codex] Historical result | Frozen V4 | Exact counts |
|---|---:|---:|
| Correct first emitted ID | 0/222 | 1/222 |
| Correct first content ID | 0/222 | 1/222 |
| Correct first complete word | 0/222 | 0/222 |
| Exact IDs through EOS / exact bytes through EOS | 0 / 0 | 0 / 0 |
| Natural EOS / reached cap | 19 / 203 | 0 / 222 |
| Missing read / invalid BOS | 0 / 0 | 0 / 0 |
| Cold process upper median | 677.976 ms | 22.703 ms |

[codex] The first error stayed at offset zero on 221 histories. On the remaining history, V4 emitted the standalone space, ID 223, where the reference began with 439. The count reader emitted 439 and then 560 where the reference required 82. Neither arm completed the first word. Across all 222 histories, the count reader's first error used a four-ID suffix on 187 occasions, each with support 97,932. The other 35 used eight-ID suffixes with support 75–697. V4 started 204 replies with standalone space and counts started 212. Cold process times include loading, generation, tracing and exit in fixed V4-then-count order on Wick. [Physical capture](evidence/device-complete.json) · [Opening exposure](INTERPRETATION.md)

[codex] The synthetic physical controls checked both orders of split and disjoint input, exact original-ID votes at all nine depths, a 2,325,646-cell production merge, the two rank boundaries and cold GPU and Rust readers. A wrong build digest and a validly hashed GO carrying the wrong binding both refused before full fit publication. [Independent FIT](FIT.md) · [Full release](FULL-GO)

[codex] After the V4 serving change in PR #196 landed, a Wick rebuild from 7b0cc3752 replayed the same 222 histories. Raw ordinary traces, outputs, original IDs, stops, and all 6,942 recorded carry/history boundaries matched the previous executable. Matching against the frozen device rows also gave zero differences. Six focused native tests and five historical-driver tests passed on Wick. Timing in the table belongs to the original release. [Ordinary comparison](evidence/v4-fast-ordinary.json) · [Frozen device comparison](evidence/v4-fast-device.json) · [Serving change and carry-horizon measurements](../../end-to-end-integration/antigravity-8/REPORT.md)

## Skills used

[codex] The native-space-cycle skill supplies the shared integer state and replay requirements. Count training adds exact votes in the original-ID space. The cold Rust and CUDA readers consume the same packed integer bytes. V4 uses its existing frozen integer checkpoint and the ordinary chat path established in 4386.

## Still open

[codex] The next weight experiment should establish that changing upstream evidence changes which answer the native writer emits. First qualify an authentic paired TRAIN panel with different answer IDs, a shared question, and a genuine shared suffix or measured identical count keys. Cross the requested person with the asserted fact and include an unsupported case. Score the correct source and first answer ID against the strongest rival across the full candidate field, then grade self-fed replies through EOS. The existing 89 pairs share only 16–46 trailing IDs. They qualify a measured comparison on those distances. The strongest structural comparison needs 64 identical IDs. [TRAIN suffix census](evidence/train-pair-suffixes.json)

[codex] This cohort is historical. It contains no eligible same-question, different-answer pair. Useful open-ended dialogue, held-out paired source choice, calibrated abstention, durable recall and reasoning on a normal laptop or in a browser each require their own evidence.

## Plain summary

[codex] We gave the two models the same amount of storage and asked each one to answer the same conversations without help after it started writing. Both usually began with a space, and neither finished a correct answer. Putting a longer stretch of preceding words into a lookup table moved the first mistake by one token on one conversation. The next training test needs two conversations with the same question and different earlier facts, so that giving the right answer to both requires reading the evidence.
