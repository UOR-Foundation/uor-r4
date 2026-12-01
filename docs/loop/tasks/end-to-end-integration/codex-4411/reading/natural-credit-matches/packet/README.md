# Reconciled 4411 source-credit packet

The packet freezes **12 unique ordinary histories** for the two independently reconciled pairs `12c00` and `0971e`. Each pair has two authentic questions and three passage editions. Edition 0 is the original. Edition 1 edits the earlier date and edition 2 edits the later date, with edit slots assigned in source order. Questions 0 and 1 ask for the earlier and later fact. These ordering labels are internal to the packet and differ from the blinded reader labels.

The unique rows have **72 supervised IDs including 12 EOS**. The separate treatment projection has **four directional blocks with four lane references each**. Every block references the two questions on the original and the two on just one edited edition. Each original history appears once in the unique roster and is referenced from both blocks for its pair. Across all 16 references the projection has 96 supervised IDs including 16 EOS. Neither packet is a new fitting or evaluation release.

| Pair | Prompt IDs | Serialized question IDs | Absolute source K/V times | Next-ID prediction input times | EOS token time |
| --- | ---: | ---: | --- | --- | ---: |
| `12c00` | 207 | 17 | 6–9 and 115–118 | 206–211 | 212 |
| `0971e` | 294 | 16 | 6–9 and 77–80 | 293–298 | 299 |

Time is the zero-based index in the original token history, including BOS at index 0. A source time indexes the input token whose K and V projection contributions are under consideration. For a prefix of length `p`, the six supervised tokens occupy `p` through `p+5`. The stock next-ID input times are one earlier, from `p-1` through `p+4`. The ordinary response mask marks all six target tokens. The separate EOS mask marks only the terminal EOS token and the row also records the input time that predicts it. See the [stock packet convention](../../../panel/README.md).

## Contents and checks

- `unique-histories.jsonl` contains an ordinary 4411 prompt with original IDs and user message, teacher-forced IDs, the reference target original IDs, response and EOS masks, time coordinates, and same-edition question and same-question edition links. IDs are consecutive in `pair, edition, question` order. The enclosed `prompt` objects already match the ordinary 4402 projection row shape.
- `treatment-projection.json` names each block and edit slot, with asked and rival source selectors for each row reference. Both selectors use the same histories, aligned reference IDs and loss times. For each block the two selectors match exactly as a multiset of `(edition, source K/V input time, next-ID loss input time)`. There are 384 source-position × target-time opportunities per arm.
- [receipt.json](receipt.json) records the five authenticated input hashes, protocol identity, row counts, source geometry, and packet hashes. It contains no question or passage text.

The builder reuses the unmodified [4411 ordinary encoding and annotation](../../../panel/src/packet.rs) for the prompt boundary, response IDs and byte-to-token source positions. It checks that each edit changes exactly one date digit and changes prompt IDs only inside the edited source span. At a fixed question, either edit preserves the final 64 prompt IDs byte for byte and changes the reference answer only when the question asks for the edited fact. At a fixed edition, question swaps affect just the serialized question region of the prompt and retain target and source time coordinates.

The selected source articles must both belong to the same 24 opened TRAIN identities. The two selected articles and all six normalized passage variants are distinct within the new packet. All four question IDs and normalized question texts are distinct. The application checks all six passages and four questions against the already released variants and checks all 12 ordinary prompt hashes against the 96 released TRAIN prompt hashes. These scoped checks found zero overlap. No held, unopened roster or pretraining data were used. The readback validates all lane joins and rejects an in-range wrong source position, a shifted prediction time, a missing EOS and a masked-off EOS without changing the sealed packet. A fresh build reproduced every packet member byte for byte.

## Wick custody and reproduction

The private packet is at `/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj/packet-stage-v1/packet`. The SHA-256 of its `members.sha256` is `da32842570930d568c26a83349baf61d96001840583041dd0adbb3de722f95a5`. The separate Wick staging directory `packet-source-v1` retains the compiled source inputs and scripts with `source.sha256` digest `9a1e8628e1d847c91c058b05ad0a15df4428f007076d18ea3a93596f348d00bb`.

Stage this crate, `4411/panel/src/` and `crates/uor-r4-tokenizer/` on Wick preserving their repository-relative paths. From this crate's directory run:

```sh
./run-wick.sh /mnt/plexpool/uor-r4-corpus/runs/NEW-PRIVATE-STAGE
./verify-wick.sh /mnt/plexpool/uor-r4-corpus/runs/NEW-PRIVATE-STAGE/packet
```

The runner requires a new directory and checks the two-tier packet seal before exiting. The verifier reads the sealed packet and runs all mutation checks in pipes. Only the compact receipt belongs in Git. No model or GPU dispatch ran.

## [codex] How many correct answers can the controls produce?

[codex] On these 12 unique histories, an oracle that knows the article and question but ignores the edit can get **8/12 complete answers and 68/72 teacher-forced IDs**. The last 64 original IDs give the same ceilings. An oracle that knows the passage edition but ignores which question was asked can get **6/12 and 66/72**. Neither oracle can get all six replies right on either article. The two article scores therefore test something the individual reply count can hide. A single fixed answer chosen without prompt information can also succeed twice. These are ceilings on this TRAIN packet. [Counts for all six input conditions](blind-ceilings.json)

[codex] To compute full-answer ceilings, group the twelve references by the permitted input and choose the most frequent full answer for each group. To compute token ceilings, include the preceding gold answer IDs in that grouping and elect the most frequent next ID. An independent implementation enumerated the complete reference choices and reproduced the two principal controls. A planted predictor that switches only one edited answer reaches 9/12 and zero complete articles. The Wick calculation is retained in `/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit-blind-ceilings.VNwRBZgo`, manifest SHA-256 `ebd7396c53e28a2d53c389601bf23beaa5883b53970962f88d00d88c0cf3124e`.
