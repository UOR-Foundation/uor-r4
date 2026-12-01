# Ordinary source-reader data and grading

The builder verifies the exact released 4402 projection and truth and the real
literal-roles v2 tokenizer. All 128 prompts retain the original message bytes
and reproduce the original prefix IDs. The packet has 32 SQuAD TRAIN rows and
32 D87 TRAIN rows per cohort. Each SQuAD cohort has sixteen two-question pairs
with the same visible passage. The development articles and components were
held out of this fit, but prior 4383 source-reader fitting saw 32 fit and 31
development questions. Earlier 4330 fitting saw 10 and 8. The D87 draw contains
32 distinct source groups per cohort. These are historically exposed
development inputs.

The same punctuation-based splitter used by the ordinary client identifies
prospective source and question ranges on the actual current-user IDs. The
training supervision independently locates the published answer bytes in the
visible passage and maps them back to whole original tokens. Literal-roles v2
normalizes line endings, trims message content, and inserts a leading space.
The mapper applies those transformations to the byte boundaries. It tracks
opening and full lexical-ID equality to the ordinary answer as separate checks
even if an original source occurrence can be located.

Fit and development prompt files contain the original messages and row ID only.
Aligned and exchanged files contain the inferred source and question IDs and a
half-open answer range. The two labels exchange complete spans between the two
questions sharing the original passage. A positive pair whose ranges fail either
arm's bounds remains in all panels with an explicit fitting exclusion. D87 rows
have no supervised source range. D87 ordinary generation can make correct
replies that differ from the donor reference.

The initial 16-token span bound admitted 12/16 fit pairs and 11/16 development
pairs. Before fitting or scoring, the span limit increased to 31 lexical IDs
because the released experiment permits 32 proposals including EOS. The source
and question bounds stayed at 512 and 64. Wick retains both input versions. The
current version admitted 15/16 fit pairs and 12/16 development pairs. The
released answers at all 64 annotated SQuAD occurrences had identical isolated
and passage lexical IDs, including the opening. The splitter produced a layout
on 30/32 fit and 28/32 development rows, exactly on the published split for 30
and 24. The respective annotated-span reconstruction ceilings given the actual
layout and bounds were 30/32 and 26/32 rows. These are input representability
checks before any learned choice or generated terminal token. D87 parsed a
candidate layout on 1/32 fit and 3/32 development rows.

Run the data build from the checkout using a private Wick output directory.

```sh
umask 077
unit=/mnt/plexpool/uor-r4-corpus/runs/codex-4403-question-source.6zad0XS4
parent=/mnt/plexpool/uor-r4-corpus/runs/codex-4402-natural-weight.mKabBrQd
tokenizer=/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
crate=docs/loop/tasks/end-to-end-integration/codex-4403/data
CARGO_TARGET_DIR="$unit/data-target" cargo build --offline --locked --release --manifest-path "$crate/Cargo.toml"
tool="$unit/data-target/release/v4-source-reader-data"
"$tool" build "$parent/paired-panel" "$tokenizer" "$unit/NEW-DATA"
diff -r "$unit/data-v2" "$unit/NEW-DATA"
"$tool" grade "$unit/data-v2" "$tokenizer" development DEVELOPMENT_CAPTURE_JSONL
```

The grader joins private truth after the client capture completes. It verifies
the original prefix, decoded output bytes, trace source addresses, and
termination. Paired source wins require both opening addresses to favor the
same assignment. Exact replies require all original IDs through EOS. The
first-error offset uses the full ID stream, so an incorrect or missing EOS
remains visible. D87 measures false source entries, opening IDs, and changes
relative to the stock run on the same ordinary prompts. These are mechanical
reference and intervention checks, with no human judgment of donor answer
quality.

Wick independently reproduced all eight current packet members byte for byte.
The data-v2 manifest SHA-256 is
`85f4b093efb8c6f4a16865288c33601932997304eb5d74ca69e07726b6938223`.
The Wick build of the builder and grader has SHA-256
`37b5de1324df74dc5868e874580d3ebf40bd9942b1adcc714db43813fee81f48`.
