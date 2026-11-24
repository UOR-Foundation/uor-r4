# Read back the Wick run

The sealed run root is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind`. On Wick, run the following with a new destination on ZFS. It verifies the preflight files, regenerates all four arms and all text-client conversations, then compares raw and scored bytes with the originals.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind
bash "$r/analysis/replay-wick.sh" "$r" /mnt/plexpool/uor-r4-corpus/runs/NEW-factbind-replay
```

The evidence archive contains the independent capture and grading scripts, both panels' ordinary scripts and reference packets, all candidates' raw streams, per-row scores, native executable and auxiliary reader state, and the source patches and identity inventories. It omits bulk Git source checkouts, build caches, the previously stored D11 and duplicates of the stock and experimental reruns. The first three paths in the archived `capture/frozen-inputs.sha256` identify the stock client, D11 and client tokenizer on Wick. This laboratory replay recipe resolves paths under the original Wick run hierarchy. For an offline grade of the archived scores, validate its `SHA256SUMS`, extract it, then check `grades/graded.sha256` from the extracted grades directory and `raw.sha256` from each extracted results directory. To regrade, use `grade/grade-wick.sh EXTRACTED_ROOT EXTRACTED_ROOT/results NEW_GRADES_DIR`; compare the resulting `graded.sha256` with the archive's copy.

The reader rebuild starts from a Git archive of `d4430f76074760ade107e082434cc4e2a55bbfef`. The writer rebuild starts from the sealed predecessor in the adjacent `20261124-codex-preemit` run. The individual build recipes identify the Rust toolchain, native sources and retained runtime input digests. The auxiliary reader must be installed alongside its state as documented in the reader notes. [Reader](../reader/README.md) · [Writer](../writer/README.md)
