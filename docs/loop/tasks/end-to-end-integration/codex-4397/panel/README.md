# [codex] Frozen corrected-fact boundary panel

The calibration split uses Maya and Oscar and asks for a replacement code. The
challenge split uses Nina and Victor and asks for a newly assigned shade. Each
uses its own opening question, prior assistant wording, correction, fact
wording, distractor sentence and final request. The final user turn identifies
the requested person before either current fact. Each split crosses the same
six binary factors as the [4396 panel](../../codex-4396/panel/README.md).

| ID bit | Zero | One |
|---|---|---|
| 5 | First listed subject | Second listed subject |
| 4 | Requested fact first | Rival fact first |
| 3 | One neutral sentence after both facts | Twelve repetitions of the neutral sentence |
| 2 | Requested red | Requested blue |
| 1 | Rival red | Rival blue |
| 0 | Prior red | Prior blue |

Run `cargo run --locked --manifest-path panel/Cargo.toml -- TOKENIZER OUTPUT_DIR`
from the unit directory with the 4395 dispatch tokenizer and a new output path.
The generator checks its tokenizer SHA-256 and binds the stock literal-role
protocol 2 encoder used in 4396. All 128 role histories admit both one-token
responses through EOS with IDs `red=677`, `blue=924`, and `EOS=1`. Each
value swap changes exactly its own source token. The far histories retain the
same final 64 prefix tokens across all current and prior value combinations
for the same subject, order and split.

Under each split, `full` ends at the ordinary assistant answer boundary.
`requested` ends at the requested color token, even when the requested fact
is second. `both` ends after the period completing the second current fact.
Each directory contains the 64 role files and a 4396-format
`projection.jsonl` with row IDs 0–63. The two early directories use the
protocol-2 open-history encoding for their shortened role files. The
generator checks that each is an exact token prefix of the full projection.
The near and far histories share both early prefixes byte for byte.

Each split's `roster.jsonl` holds the 4396 truth fields and the new
`requested_prefix_len` and `both_prefix_len` fields. The full serving path
consumes the corresponding `full/projection.jsonl` and role files.
`value-ids.json` at the output root contains the ordered binary candidate IDs.

The Wick fixture root is
`/mnt/plexpool/uor-r4-corpus/runs/codex-4397-state.9IeSIchJ/panel`.
The sibling `panel.SHA256SUMS` binds all 393 output files and has SHA-256
`44feeab52c8da93fcf22b2fa150eae699e66c429aaa731eb6708e849aad80bca`.
