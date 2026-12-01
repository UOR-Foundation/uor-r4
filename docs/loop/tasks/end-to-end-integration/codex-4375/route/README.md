# Release transition parity

The verifier reopens the checkpoint under its supplied SHA-256 pin. It rejoins the ordinary client’s committed original IDs and prompt with the matching CUDA causal prefix. It seeds the production Rust V3 step from the CUDA before-state and consumes the last copied ID once. The resulting carry and shift words, state count, ordered PKM slots, hidden coordinates, coarse scores, elected coarse and fine coordinates, winning fine score and original vocabulary ID must match the physical capture. The ordinary trace binds the prefix, copied IDs, count, before and after state digests, and first free original ID. Route words and scores are directly compared between the Rust reference and CUDA.

On Wick, run `bash build.sh NEW_BUILD` against the cached dependencies from the pinned ordinary-client build. Run `NEW_BUILD/release-route-parity MODEL MODEL_SHA256 CAPTURE_PANEL` after verifying the capture archive manifest. Redirect stdout to a new path. The complete JSON receipt binds the CUDA file and individual ordinary traces. The verifier refuses a mismatch before writing a success receipt.

For both panels of one sealed endpoint, run `bash verify-endpoint.sh VERIFIER VERIFIER_SHA256 MODEL MODEL_SHA256 ENDPOINT_CAPTURE NEW_READBACK_DIR NEW_RECEIPT`. This checks the capture manifest and requires 12 natural and 16 regression transitions before writing a coordinator receipt.

The sealed 4374 baseline and reciprocal endpoints each passed 16 release transitions. A planted change to one ordered PKM slot and a separate change to one after-carry word failed at their intended checks. Build and calibration receipts are in `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4375-route.al08iWG4` on Wick.

Unit 4375 verified all **84 releases** across the frozen, aligned and exchanged endpoints. Each endpoint passed 12 natural and 16 regression transitions. The coordinator directory `20261128-codex-4375-supp.Hn8JiBR0` contains these endpoint seals.

| Seal | SHA-256 |
| --- | --- |
| `route-frozen.json` | `de8bccfed8b2941caaa1daafb6ade0eefd5a7d609a7df7203c619d4cfa6ed1ef` |
| `route-aligned.json` | `1099d0cd1de0b644aa2c717274665d4ce28b8b64b85e662e542fcb5f47caf1b0` |
| `route-exchanged.json` | `8a76b4261aa7cc6d1660cead30fe45f0a08c1150d39e6030eb99edbe329fa861` |
