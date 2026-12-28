# Preserve both stages of the R4 vocabulary choice

## What did not work, first

[codex] The signed row kernel alone cannot reproduce a two-stage vocabulary decision. In the constructed boundary case, dropping recall returns token 0 at 2,048. The supplied recalled token 2 belongs to a third, unselected cell and wins at 2,049. The test checks both exact outcomes.

## What changed

[codex] Added a borrowed CSR v1 selector and tests to the isolated library. It uses the packed integer dot, signed shift, low-ID ties and optional saturating boost. It reports the ordinary choice, final choice and full-scan fallback separately. See the [interface and attribution](../../../../../r4/uor-r4-native/README.md). The checked interface rejects empty vocabularies, invalid signed planes and out-of-range scores. The caller supplies the already decoded table and optional recall ID.

## Measurements

[codex] Compared the isolated code with the [original selector](https://github.com/Casey-allard/R4/blob/06a39da972db687e8dcf24b5803355c3c97850a0/uor-r4-native/crates/uor-r4-core/src/p3_csr_distill.rs#L248-L326) using constructed inputs in an external host comparison. Matched packed planes and both IDs and scores for 864 cases across widths 64, 192 and 768, cell counts 1, 2 and 16 out of 256, and four activation patterns including clipping and rounding boundaries. There were 288 full scans. Omitting recall changed the winner in 268 cases, including 36 counted wins from outside the selected cells in the tied-cell layout. These frequencies describe the fixtures only.

The mixed layout put token 1 alone in cell 254 and the other tokens in cell 253. Positive biases put empty cell 255 first and 254 second. With two or sixteen cells selected the reference chose token 1. One selected cell triggered the full scan. Saturation is checked separately in the library.

## Checks run at the head

[codex] Matched all eight workspace file digests to the archive used for the comparison and offline host build, tests, formatting and Clippy on Rust 1.97.1. The committed tests use constructed inputs, including the excluded recall case. The separate comparison driver is outside this PR. Check the PR for the exact revision review and hosted results.

## Skills used

[codex] Followed the D98 transfer plan. Verified the source revision and attribution, scoped the transfer to integer selection and kept private data and runtime selection outside the change.

## Still open

[codex] Loader integration, actual address formation, model quality, native and browser parity, runtime costs and M4 qualification remain open.

## Plain summary

[codex] A reader can see whether the recalled word changed the answer and when an empty selection led to a full search.
