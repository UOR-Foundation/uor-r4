# Matched TRAIN input

The input materializer runs static source verification and byte copying on Wick.
It requires Bash, GNU coreutils, jq and rustc with the 2021 edition. Run it from
the checked-out unit with a fresh destination on the private Wick dataset.

```sh
./input/materialize.sh /mnt/plexpool/uor-r4-corpus/runs/<private-run>/intake 256 32768
```

The pilot uses the first 256 scheduled parent histories (two batches of 128)
followed by all 178 adaptation histories in tape order. The small slice uses
the first two histories of each source. The two source partitions have separate
shards. The second argument sets the parent prefix length, up to 426,590. The
third sets the maximum raw rows per shard, up to 32,768. A history must fit
whole inside a shard or the materializer refuses the run.

## Source verification

The parent UORT path and hash are the exact historical TRAIN input published in
the [Gate 1 dispatch](../../../end-to-end-integration/antigravity-3/dispatch.sh),
[Gate 1 source pins](../../../end-to-end-integration/antigravity-3/SHEET.md) and
[step-3333 exposure](../../../end-to-end-integration/codex-4360/evidence/train-exposure.txt).
The step-3333 [epoch loop](../../../end-to-end-integration/antigravity-5/butterfly-v3/src/main.rs)
sets the first-epoch mask from original non-BOS IDs, uses 257-ID slices within
each document, and shuffles the complete list before batching. The verifier
reconstructs that ordered schedule from the original corpus and compares each
batch, slot, source offset and length to the canonical exposure ledger. It
compares every historical target in order against the UORT bytes. The first
ID of each chunk comes from the same pinned UORT bytes, whether BOS or content.
Its reset flag excludes it from supervision while preserving it in subsequent
suffixes. The original response mask is hashed for custody.

Adaptation uses the ordered tokens, physical mask and receipts of the paired
intake. The verifier checks all 178 rows for contiguous source extents, actual
opening ID, preceding assistant EOS positions, final EOS, full-prefix and
target SHA-256 digests, and the exact supervised IDs against the canonical
adaptation ledger. The full history, including every masked ID, is retained.
The [historical exposure](../../../end-to-end-integration/codex-4371/evidence/count-exposure.json)
and [adaptation intake](../../../end-to-end-integration/codex-4371/evidence/train-intake.json)
provide the pins.

## Output format

- `pilot/` and `small/` each contain `parent-NNNNNN.bin` and
  `adapt-NNNNNN.bin` shards in source order. Each row is an original ID as
  little-endian u16, then one reset byte and one mask byte. The first row of
  every history has reset 1. Every other row has reset 0.
- `shards.tsv` has fields `name`, `stratum`, `history_start`,
  `history_end`, `original_rows` and `target_rows`. History indices are
  zero-based and half-open within the named source. `target_rows` counts
  mask-positive, non-reset rows.
- `orders.tsv` lists `name`, `order` and `eligible_updates` for each
  shard and each registered order (0, 1, 2, 4, 8, 16, 24, 32, 64). These
  counts include masked context when computing the available history.
- `small/oracle.tsv` lists decimal reset, original ID and mask with no
  header. Independent byte seeks and numeric decoders reconstruct the
  four selected histories directly from the pinned source files. The
  materializer compares this stream to decoded binary output.
- Each set's `SHA256SUMS` covers its shards and metadata. The outer
  `inventory.sha256` binds both set manifests and the source verification
  receipt. Source files, original IDs and intermediate adaptation receipts
  stay on Wick.

The pilot contains 60,037 parent rows, including 59,781 targets, and 177,895
adaptation rows, including 5,900 targets. The small slice contains 514 parent
rows and 2,096 adaptation rows, with 512 and 113 targets respectively.
