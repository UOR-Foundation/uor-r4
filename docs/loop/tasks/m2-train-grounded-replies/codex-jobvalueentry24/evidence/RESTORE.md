# Restore the third value-entry comparison

Wick keeps the run under `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobvalueentry`. The report links to the dataset revision and gives the detached FIT digest. The archive includes the genuine two-turn captures, addresses, frozen grading inputs, raw writer records for all four arms, and the recipes for the writer and graders. Offline grading uses GNU tar, zstd and jq. The previous [job-successor experiment](../../codex-jobsuccessor24/evidence/RESTORE.md) supplies the pinned D11 and serving dependencies for an executable replay.

Download the two files from the linked revision and set `fit` to the digest in this report. Run these commands in the download directory with fresh output paths.

```sh
sha256sum --strict -c SHA256SUMS
mkdir restored
tar --zstd -xf evidence.tar.zst -C restored
bash restored/grade/grade-offline.sh restored restored/results new-grades "$fit"
bash restored/analysis/recount-wick.sh restored restored/results new-traces
bash restored/analysis/verify-wick.sh restored new-grades new-traces new-agreement
bash restored/analysis/release-wick.sh restored restored/results new-traces new-release
cmp new-grades/SCORES.sha256 restored/grades/SCORES.sha256
cmp new-traces/recount.sha256 restored/recount/recount.sha256
cmp new-release/release.sha256 restored/verification/release-primary/release.sha256
```

The file `new-traces/paired-rows.json` holds both passes of every repeat for all three arms. `new-traces/example.json` shows each token and physical address for one matched prompt. Each arm’s `*.path.json` contains all rows, including the selected and competing source-period offsets, native post-period emission and first wrong token. The files `new-release/*.release.json` give the winning Ladder address or EOS row at the next decision.

To rerun the four writer arms from the original Wick layout and check the raw streams and scores after new process loads, use the same digest and a new output directory.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobvalueentry
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-replay "$fit"
```
