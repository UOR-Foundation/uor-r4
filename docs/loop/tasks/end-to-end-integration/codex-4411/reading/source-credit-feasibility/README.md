# [codex] Is a requested-versus-rival source omission matched on 4411 TRAIN?

The four-history article block supports an exact **source-position** swap in all 24 articles. It does not support an exact joint match of source position and absolute loss time in any article. The cleanest available subset holds source width and supervised answer length fixed on four articles. Even on those four, the different serialized question lengths shift the loss horizon.

## Released input

On Wick, `./run-wick.sh` authenticates `train-v1/SEALED` and every packet member against the released member-manifest SHA-256 `e0981a016038053231a5818f27d6ac5c3b354c470d0435fe0e43041f30b6a9a1`. The filter checks the TRAIN census, truth and projection schemas, original-ID tokenizer pin, 24 groups with 96 ordered lanes, and the trainer's aligned and exchanged histories and masks. For every group it verifies that exchanging the questions preserves each source's absolute token interval and IDs within a passage version. Editing the passage preserves both intervals, changes the edited source IDs and leaves the other source IDs identical. The source intervals come from the existing byte-overlap readback. The panel builder stores distance `prefix_length - 1 - source_index` from the opening prediction input. [Source annotation](../../panel/src/packet.rs#L184) · [TRAIN lane and census assembly](../../panel/src/packet.rs#L447)

```sh
./run-wick.sh > aggregate.rebuilt.json
cmp aggregate.json aggregate.rebuilt.json
```

The Wick run at `codex-4411-source-credit-final.E8NPgTXB` reproduced [the aggregate](aggregate.json) byte for byte. A scratch mutation that added one to a census prefix length was rejected by the independent row join. Aggregate SHA-256 is `a1cc78c07ef7991ec9872ede006698bff90a2beece0acc7a8aff5b881d502449`.

## What matches

For each passage version, let its two source intervals be S₀ and S₁ in mention order. The requested-omission arm drops the K/V contribution at S₀ on question 0 and S₁ on question 1. The rival-omission arm reverses the two source masks. Both arms replay the same aligned inputs and targets. Neither swaps source content or takes the label-exchanged answer tape. Across both versions this drops each original source position once per version in both arms, even if the two spans have different widths. The signed requested-minus-rival start displacement reverses on every question switch. Across all 96 histories, 48 requests target the earlier span and 48 the later. The starts are 6–288 original positions apart.

| Match across requested and rival omissions | Articles |
|---|---:|
| Passage version and exact original source positions, including span width | 24/24 |
| Equal width of the two spans within each history | 4/24 |
| Passage version, omitted site and relative answer offset | 7/24 |
| Passage version, omitted source age at the first answer prediction | 1/24 |
| Passage version, omitted site and absolute EOS prediction input | 1/24 |
| Passage version, omitted site and absolute input for every supervised target | 0/24 |

The seven answer-length matches are articles 2, 5, 8, 12, 17, 19 and 20 in sealed order. The only opening-age match is article 7, which has unequal target lengths. The only absolute EOS match is article 18, where the four-ID question-length shift offsets the four-ID target-length difference. Same-question passage edits leave both prompt and target lengths unchanged on all 24 articles.

| Equal-width article | Widths | Source-start gap | Question 1 minus question 0 prefix length |
|---|---|---:|---:|
| 5 | 4 and 4 | 139 | −9 |
| 8 | 4 and 4 | 182 | −4 |
| 17 | 4 and 4 | 7 | −8 |
| 19 | 4 and 4 | 7 | +5 |

These four each have six supervised IDs in every lane, including EOS. Three edit the earlier fact and one edits the later fact. This subset holds width and relative answer-offset exposure fixed while allowing a signed mismatch in source age. It is a small premise cohort with mixed source gaps.

## Target-length and EOS effects

All 654 supervised IDs, including 96 EOS, are present in both omission arms. Each arm omits 500 source positions across the article blocks. A position-by-target opportunity is one omitted source position paired with one later supervised target in that very lane. It is a combinatorial exposure count. Native gradients also depend on gates, routes, adjoints, cancellation, and optimizer state.

- Full roster requested/rival omission covers **4,224 / 3,312** position-by-target opportunities. The **912** excess is entirely lexical (**3,724 / 2,812**). Each arm has **500 EOS** opportunities, with the absolute EOS time matched only in article 18. Seventeen articles have higher requested-omission opportunity counts, seven tie and none favor rival omission.
- The equal-width subset covers **384 / 384** opportunities, **320 / 320** lexical and **64 / 64** EOS. Its 96 actual supervised events include 16 EOS. Relative answer offsets match; absolute loss time and EOS time do not.
- The existing label-exchanged tape changes target length on **68/96** histories. It is a useful separate control, but switching to that tape at the same time as the source omission would mix a different intervention into this comparison.

These data support a bounded comparison of **which original source positions deliver credit under the existing four histories**. They leave question framing and source-to-loss time as limitations. A claim that source specificity itself caused a benefit would need an additional question-length- and target-length-matched input or a narrower control. The aggregate is not evidence of actual weight changes or ordinary generation.

## Gradient witness before an optimizer experiment

The 4410 patch samples incoming carry and local read credit, gated bound credit and the K/V/Q projection adjoints at layer index 4. It snapshots the three contiguous gradient banks around the stock projection pullbacks and subtracts modulo 2⁶⁴. Its single-block restriction is essential because these arrays are shared across history blocks. [4410 observer and restriction](../../../codex-4410/device/observer.patch#L29) · [Signed bank difference](../../../codex-4410/device/observer.patch#L82)

For 4411, run the observer separately on each of the four lanes, from the same checkpoint and reset state, with the full aligned mask and terminal target retained. Check each lane's complete gradient, loss and final carry/shift against isolated stock CUDA. The modulo sum across all four lane tapes must recover the measured four-block stock parameter words, and the complete isolated gradients must reconstruct the full stock flat buffer. For each omission subtract just the selected original-position K/V words from that same measured group total. Keep Q, the forward history, target mask and every other bank fixed. Compare the stock optimizer from identical initial moments and seed, including a null and a planted sign-cancellation case, before treating a zero or a difference as an effective weight result. A global sum check alone cannot authenticate a per-lane attribution. [4410 conservation check](../../../codex-4410/device/src/main.rs#L319) · [4411 four-history stock update](../../fitter/src/device.rs#L251)

This is a data preflight. No model, optimizer, GPU or held operation was run.
