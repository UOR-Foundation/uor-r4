# Restore the bound instruction study

The run lives on Wick ZFS at `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state`. Its sibling ending in `-archive` contains closed original transcripts, native and fitted artifacts, original signed parent and codec, fit inputs, compiled clients, CUDA executables, complete grade and device receipts, and retained unsuccessful attempts. The archive ledger lists normalized relative paths with SHA-256. The packaging script verifies every file against both locations.

The checked archive contains 69,382 files representing 5,357,301,934 logical bytes. Its manifest SHA-256 is `e63806322cbe04788280516bb82596c1c3d56068a2f7e4df9ae32d22637c6f3d`. The archive uses hard links for data already present on the Wick ZFS dataset. [ZFS receipt](evidence/zfs.json)

The portable packet contains the nine distinct prefixes above the original signed D11 and compact measurements. Restoration checks the parent digest, decompresses the verified packet, enumerates its members, reconstructs each complete D11, and compares its exact byte length and SHA-256 with the original model manifest. The signed parent is 120,755,422 bytes at SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The nine original files total 1,087,281,213 bytes. The private packet uses 482,415 raw prefix bytes before compression. [Model manifest](fit/measured/models.jsonl)

From the archived run, use an empty directory on the same ZFS filesystem for each restoration and replay. The archived scripts, signed parent, codec and raw client results suffice for this check.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
archive=${r}-archive
work="$archive/payload"
methods="$work/build/source/docs/loop/tasks/m2-train-grounded-replies/codex-4278"
restored=${r}-offline-restored
replayed=${r}-offline-replayed
(cd "$work" && sha256sum --strict --quiet -c "$archive/files.sha256")
bash "$methods/store-wick.sh" restore "$work/portable-packet-v1/upload" \
    "$work/custody-v1/signed/parent.d11" "$restored"
bash "$methods/ordinary/restore-wick.sh" "$work" "$restored/models" "$replayed" \
    "$work/custody-v1/signed/tokenizer.json"
```

Wick downloaded the three private files at revision `84d23202518900eacfe0d3750900879bdb241520` and verified 35 packet members and all nine reconstructed D11s. The three files total 32,806 bytes. The compressed archive is 29,126 bytes. The ordinary recheck then reproduced 25/25 complete traced client records byte for byte. It used one case from each of the eight excluded-family models, the first colon-free case with the eight-family model, and all 16 historical conversations. [Pinned private packet](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/84d23202518900eacfe0d3750900879bdb241520/results/codex/bound-instruction-20261125-f6da8e648ea1) · [Download and reconstruction receipt](evidence/private-restore.json) · [Per-case comparisons](evidence/restored-replies.tsv) · [Recipe](ordinary/restore-wick.sh)
