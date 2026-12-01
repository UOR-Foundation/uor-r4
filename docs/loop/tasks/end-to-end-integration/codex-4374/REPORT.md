# What the frozen writer elects after the same complete source span

## What did not work

[codex] Both frozen V3 checkpoints emitted EOS (ID 1) at all 16 releases. Each stopped correctly on 8/8 stop instructions and stopped early on 8/8 continuation instructions. Neither checkpoint passed a single pair requiring both actions. The first incorrect token on every continuation was the first unrestricted election immediately after the copied period.

## What changed

[codex] This run crosses four authored fact sets with two instruction families. Within each pair the two prompts contain identical source sentences, order and punctuation. Both request the same complete first sentence. One then asks the model to stop, the other to copy the second sentence. The unchanged ordinary client received a pinned first-span address on both sides. The subsequent election was free. Correct and exchanged reference sequences were graded separately, outside the client. There was no retraining. The previous experiment released its continuation arm inside an answer; both arms here release at a complete span.

## Measurements

[codex] On Wick's RTX 4090, the baseline and reciprocal step-89 checkpoints each scored 8/16 exact through ordinary EOS, zero instruction-driven token flips and 0/8 pairs exact on both sides. The 32 ordinary traces and their physical CUDA replays agreed at all 32 releases on the complete before/after state digests, counts and elected ID. Across both endpoints the measured endpoint windows covered 17 seconds. Incremental GPU rental cost was $0. [Baseline rows](evidence/zero.json) · [Reciprocal rows](evidence/paired.json)

| Continuation instruction, each checkpoint | First wrong offset, zero-based | Expected ID and decoded bytes | Actual |
|---|---:|---|---|
| [codex] 4 replies | 12 | 439, leading space + A | 1, EOS |
| [codex] 2 replies | 12 | 841, leading space + Th | 1, EOS |
| [codex] 2 replies | 13 | 598, leading space + F | 1, EOS |

[codex] Every pair produced different carry/shift-state words across instructions even after excluding token count from the digest. The raw CUDA records also show that all eight pairs changed their final hidden vector and at least one selected product-key memory slot on each checkpoint. A descriptive inspection of the election put six continuation failures at coarse-cell selection; two reached the requested token's cell and lost within it. These observations identify where the output became wrong. All continuation prompts were six or nine tokens longer, so they do not establish that the state represents the semantic distinction. [Baseline elections](evidence/zero-locations.json) · [Reciprocal elections](evidence/paired-locations.json)

## Checks run at the head

[codex] Independent reconstruction checked all 16 full targets against the raw messages, role encoding, first source bytes, authority pins and physical input tape. Every copy reached the expected period. Each correct reference matched all 16 expected replies, and each swapped reference first differed at release. Those reference comparisons test the grading instrument. CUDA passed 27 finite transitions, label independence and the 128-ID historical replay under the Wick lease. All frozen reader, cubin, tokenizer, model and manifest hashes were checked. [Independent FIT](FIT.md) · [Capture and restore](RESTORE.md)

## Skills used

[codex] The native-space cycle identified the exact common integer transition and verified the consumed source token, carry, shift history, count and first unrestricted election across physical CUDA and ordinary serving.

## Still open

[codex] The model still needs to learn when further text is due and where the requested continuation begins. Use natural training examples where similar completed spans can either end a reply or precede more text. Hold out whole wording and source families, balance encoded instruction length across actions, and compare a frozen baseline with a matched-budget native update. Measure both the EOS-versus-continuation election and exact freely generated replies. Where continuation wins but enters the wrong place, score source selection separately. Protect the passing stop replies. The first-span address in this diagnostic was supplied; the reserved 26 human pairs stayed sealed.

## Plain summary

[codex] The same copied sentence led to the same immediate stop even when the user explicitly asked for another sentence. The wording and length change reached the integer state and the memory reads. Neither frozen writer turned that change into a different token. This narrows the next training experiment and leaves the project milestones unchanged.
