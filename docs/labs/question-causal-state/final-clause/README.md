# Final-clause instruction carry

This Codex serving diagnostic changes the token addresses offered to the sealed #4172 instruction-carry writer. The original whole-turn treatment is `carry`. The final-clause treatment is `clause`. The strict dispatch schema and fixed D11 artifact remain the same as in #4172.

```sh
direct-retry-writer ARTIFACT clause|carry|carry-stop|carry-home|disabled both INPUT
```

## Locator contract

1. Take the existing literal current-user role fence used by `carry`. Use the frozen ByteBPE codec to recover the raw bytes of the original tokens. All byte offsets refer to the concatenation of those pieces, before trimming.
2. Require `?` as the last non-ASCII-whitespace byte. The immediately preceding `.`, `!`, or `?` separates the trailing question. The question must contain at least one non-whitespace byte in between.
3. Start the preceding sentence just after the next earlier `.`, `!`, or `?`, or at current-user byte zero. Within that sentence, the last `,`, `;`, or `:` starts the final clause. Exclude the structural delimiters and trim ASCII whitespace at each end. Every punctuation mark in these sets is literal, including one embedded in a token piece.
4. Retain original token addresses whose non-whitespace byte extent lies fully inside the half-open byte range. Exclude whitespace-only pieces and pieces with visible bytes on both sides of a boundary. A non-ASCII byte is always visible for this rule. Vote only on pairs adjacent at their original tape offsets.
5. A missing role fence, missing or empty token piece, missing question or separator, empty question or clause, or byte span without eligible token addresses produces an empty vote set. Equal overlap or zero overlap abstains. The frozen reader puts the stop row first for both stop and abstain.

The rule treats punctuation inside quotations, abbreviations and numerals as structural. This is a marked-clause diagnostic. Any coverage error, including loss of negation through delimiter placement or a joined piece, belongs in the locator readback.

For `clause`, `instruction_carry.feature.clause` records `current_user_start` and `current_user_end` as absolute token offsets, `byte_start` and `byte_end` as current-user-relative byte offsets, and `token_offsets` as the exact eligible original token offsets. End offsets are exclusive. The existing `feature.scan_start` and `feature.scan_end` bound the eligible offsets, and `feature.token_ids` lists the IDs at those offsets. A nullable offset is emitted when its range is absent. The receipt includes a locator status, matched tape keys with absolute pair start offsets, stop and home scores, the written and consumed states, and the reset disposition. The existing lookup receipt carries the actual physical row winner and its emitted token.

## Source and historical replay

On Wick, the writer source and binary are sealed at
`/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-final-clause/writer`.
The source baseline is the sealed #4172 writer at the sibling
`20261122-codex-instruction-carry/writer` run.

- Binary SHA-256 `0119324b9d5035e8296735cb1d2cf534734659b730ff694fdffe9ae8da2c5975`.
- Candidate manifest SHA-256 `930b819dde4ad83b5309a08a2d82493c3e682da0ab02f5211259935c901a1414`.
- Calibration manifest SHA-256 `d981cb55eb7cb7b8bd9f18780a65d1e1ee67b761628659922d509d6e13bb5ced`.
- Fixed codec SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

Install [locator.rs](locator.rs) as `crates/uor-r4-discrete/src/instruction_clause_locator.rs` in a copy of the frozen source tree and apply [writer.patch](writer.patch) from the root of that copy. Compile [token-pieces.rs](token-pieces.rs) against the frozen writer’s built `uor_r4_tokenizer` crate, using its Rust 1.97.1 toolchain. Generate `crates/uor-r4-discrete/src/instruction_token_pieces.rs` from the exact pinned codec. Build the direct-retry manifest with `cargo build --locked --offline --release` and run `cargo test --locked --offline --release -p uor-r4-reader-runtime` from the copied source root. The seal records the generated token table hash, checks its regeneration and confirms that the 22 stop and 52 home bank entries are byte-identical to the predecessor.

The integer state uses original `u32` token IDs, original token offsets, the existing packed 12-bit Ladder pairs, distinct integer votes, and the existing stop/home/abstain carry and one-shot release. Only the token range offered to the existing vote tally changes. The fixed artifact, physical row placement, release, reader, direct copy, miss evidence and retry paths are shared with `carry`. The historical replay oracle compares raw indexed steps, direct-copy receipts, evidence and post-job receipts through the pivot. The frozen reader’s own lookup receipts verify the two installed rows and the actual winning read.

On the 256 sealed #4172 historical rows, all nine existing modes reproduced the predecessor output byte for byte. Every `clause` row reached the pivot with the same prefix and two row placements as `carry`, and both rows qualified and were examined. The locator selected a span in all 256 rows. The carry wrote and consumed 32 stop, 32 home and 192 abstain states. All 96 reader-runtime tests passed, including role isolation, negation coverage, joined punctuation, empty spans and the no-bridge vote control. These results are historical serving calibration. The writer author did not receive or inspect held wording or outcomes.
