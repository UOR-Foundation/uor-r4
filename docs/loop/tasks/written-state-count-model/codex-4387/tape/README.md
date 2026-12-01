# Frozen V4 TRAIN exposure

This tape describes all optimizer input and target positions of the three stages
in the frozen `antigravity-7` scheduler. The program reads the two pinned TRAIN
files, hashes every byte (including the UORT header), retains the trainer's
252,000,000-token prefix and verifies the five stage totals against the frozen
report before publishing one JSON file. Use a fresh output path.

```sh
cargo run --release --locked -- <train-corpus-dir> <new-tape.json>
cargo run --release --locked -- verify <tape.json> ../oracle/oracle.json ../oracle/coordinates.json
cargo test --locked
```

The JSON uses schema `uor-r4.v4-train-exposure/1`. For each stage and lane in
ascending order, `spans` contains `[logical_start, source_start, length]` triples.
Coordinates are zero-based token indices. A span's UORT bytes start at
`64 + 2 * source_start` and its raw mask starts at `source_start`. Spans cover
`[0, steps * seq_len + 1)` in lane order. The first `steps * seq_len` tokens are
inputs. Each input at logical index `i` uses the target at `i + 1`, including
the final lookahead. Pretraining derives the effective mask as one for a
non-BOS token and zero for BOS. SFT uses the original mask byte, with any
nonzero value selecting a label. Carry continues across window edges and resets
before consuming a BOS input. BOS contributes one available suffix token after
the reset. Source spans only describe scheduled dialogues, with the last span
of each lane clipped at the terminal lookahead as needed.

Per-lane hashes cover LE u16 tokens and effective u8 masks. The unique prefix
includes terminal lookahead. The packed-window hashes duplicate each interior
endpoint because it is both the previous window's lookahead and the next
window's first input. Coordinate verification hashes each lane's ordered span
triples as three LE u64s per triple, then combines the raw lane digests in
ascending order into one SHA-256 per stage.

The census counts a supervised label once at every supported depth for which
the suffix ending at its input is long enough. Depth zero requires no context.
A dialogue with a supervised target is attributed to the input's dialogue.
Window-end supervision includes the terminal lookahead. Weighted target units
are an EOS emphasis diagnostic. SFT uses four times the nominal loss and
gradient contribution for selected EOS targets, with the trainer's saturation
rules. Count replay retains one vote per selected label.
