# Ordinary window-pair readback

On Wick, run the reducer against the sealed ordinary protocol-2 captures. (The recorded run used `$R/results-v1/independent/v4`.)

```bash
bash "$recipe/available-wick.sh" "$R" "$out"
```

Each cohort verifies the frozen panel, the raw capture, both grade seals and the signed tokenizer digest. Four stable sample IDs are reconstructed with the frozen trace grader and checked separately at the raw word positions for returned token IDs and physical source addresses. The comparison verifies both readback seals and their enrolled row and pair identities. Use a fresh output root for a revised recipe.

- Main held visible and authenticated output counts use the 256 positive commands. An additional 64 single-role negatives carry optional text targets and are separately counted. Reached negative rows can defer explicitly, abstain without a matching row, or return a signed-parent-equivalent payload. An explicit policy deferral and a payload match are different checks.
- First visible mismatch uses zero-based offsets over the returned token IDs through EOS, with an absent ID reported as null and the signed BPE piece reported beside each ID. First same-ID wrong physical origin looks at expected copy positions, including cases where the wrong source supplies the right visible token. The physical count excludes absent reads.
- Strict role direction requires the expected opening on both pair members and original-source copy through the first period. Strict ending direction requires a real ending-reader dispatch and correct opening, three original authenticated releases, and the expected ending reader target. The stop row then needs EOS at the decision, and the continue row needs the first authenticated read of the fourth statement. Pair discharge coverage counts both sides reaching the reader. A wrong opener or earlier copy failure suppresses strict ending credit even when a later token happens to agree.
- The 16 regress rows check retained exact tokens through EOS. Their reference contains no unit-level physical cursor labels. The 16 stops rows are individually scored and their IDs do not form paired stop/continue comparisons.
