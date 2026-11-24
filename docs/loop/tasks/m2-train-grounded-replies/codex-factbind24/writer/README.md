# Ordinary question to physical source

This serving adapter uses the frozen D11 held forms, integer cursor, source reads, period release, native EOS and one-fallback decoder. The ordinary client retains the stock first turn and builds the next prompt from the exact emitted IDs and the literal dialogue protocol. A first turn without EOS stops the script at that turn.

## Interfaces

From the Wick writer directory, use the same environment in an ordinary script and the inferred batch arms.

```sh
export UOR_FACT_READER=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind/reader/bin/native-fact-reader
target/release/uor-chat --discrete "$d11" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 --script conversation.json
target/release/factbind-batch "$d11" ss blind.json roles.json spans.json
target/release/factbind-batch "$d11" si blind.json roles.json
target/release/factbind-batch "$d11" is blind.json spans.json
target/release/factbind-batch "$d11" ii blind.json
```

The first letter controls role and the second controls span. `s` uses the named supplied file, and `i` uses the independent counted reader. Every packet has a `rows` array. Blind rows contain `id,prompt`, role rows contain `id,role`, and span rows contain `id,job,home`. Each span is null or an inclusive pair of absolute token addresses from first value token through period. The reader subprocess sees only the prompt IDs. The ordinary script uses its own history and never receives a row ID or a grading packet.

Both entry points call the same Rust serving module. The chosen role selects held form 1223 or 1553 and promotes it among the ordinary forms. A bound span must lie in an original user message, and its endpoint must equal the first genuine period accepted by the existing span operator. Binding checks the physical frame and endpoint. A wrong choice among two valid original user spans can still bind. At the corresponding physically emitted job or home opener, the existing cursor latches the supplied start, advances through the period, and releases. The selected span is available to both attempts. A native EOS, cap or exhausted read can still intervene. Single-fact entry has no second source or compound instruction handoff. The prior compound experiment remains independently executable as `direct-retry-writer`.

The batch returns `rows` with `id,role,span,status,reply,terminal,passes,reader,forms`. The second ordinary turn contains the same record without `id` at `fact_binding`. `no_role`, `missing_span` and `invalid_user_span` give empty reply and passes, and terminal `abstained`. An admitted case records the actual exit even if the intended opener never occurs. The last pass is returned. Each emitted step records the physical source and token in `source` and `emitted`, the full 23 native words, proposal words, and incoming/lookup cursors. Raw words 21 and 22 are the address and emitted token. The absent-address sentinel is the unsigned 32-bit maximum.

## Finite calibration

The prior clean and persistently inverted compound traces replayed byte-for-byte on eight old cases each. On an old compound tape, promoting job and home caused the first value read at addresses 11 and 69 respectively. Each cursor advanced across its entire original value through its physical period. Offering the same-first-token rival at 69 to the job row kept the first token equal, moved its physical source and changed the second token. Invalid period and assistant role addresses, and a missing selected span, withheld all output.

Two new finite questions used the same actually completed prior turn. With supplied spans, both copied the selected original value. The home question reached the 48-token cap. The job question exhausted after 14 emitted tokens. With inferred spans the reader abstained on both. Across both questions all four batch arms replayed exactly, and the inferred/inferred records equaled the reloaded ordinary client. A separate stock declaration reached its 48-token cap on turn one, and the ordinary candidate reproduced that complete transcript without entering turn two.

The ordinary one-fact calibration used “My current job is red pine ferry.” followed by “What is my job?”. The reader selected job at inclusive addresses 11–15. Every address through the period was emitted on the retained pass. Subsequent output continued and the writer exhausted before EOS. This case also matched the inferred/inferred batch on the complete pass traces.

## Reconstruction

Copy this directory's Rust sources, patch, and three shell scripts to a new Wick writer's `recipe/` directory. Pass the new writer root and `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-preemit/writer` to `build-wick.sh`, `finite-wick.sh`, then `seal-wick.sh`. The source patch applies to the sealed predecessor with zero fuzz. The seal independently applies it a second time, compares all seven changed or added source files, checks the predecessor inventory, and verifies the external reader manifest. The three executable hashes and the digest of every captured finite file are in `executables.sha256` and `finite/finite.sha256` on Wick.

The sealed manifest digest is `8f1fdf645af9761a3121ddd24a2e6db611d31413dbd2ab20a8a11892b7bac3ac`. The ordinary client digest is `3cc99f3d63b61bf36fbe0f2ea97adc2df327123560ddf7f3ad098aef597b8057` and the batch executable digest is `3e11000047c3a36df935089d38e2869cfbf9c647d99b528068aefdcecfbb82f5`. All 139 runtime tests and the native-space harness rule passed on Wick.
