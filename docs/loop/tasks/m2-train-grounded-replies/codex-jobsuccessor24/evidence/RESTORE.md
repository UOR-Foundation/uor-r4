# Restore the repeated job successor traces

Wick keeps the original files beneath `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobsuccessor`. Use the report's pinned dataset revision and detached FIT digest. The archive includes ordinary conversations, both equal-token addresses, frozen grading inputs, all four raw writer streams, the rebuild recipe and the integer executable. It can be scored offline with GNU tar, zstd and jq. The [previous Wick measurement](../../codex-jobopener24/evidence/RESTORE.md) supplies the prior executable, D11, tokenizer and runtime reader paths for live replay.

After downloading both archive files from the revision in the report, set the shell variable `fit` to the digest and choose fresh output directories.

```sh
sha256sum --strict -c SHA256SUMS
mkdir restored
tar --zstd -xf evidence.tar.zst -C restored
bash restored/grade/grade-offline.sh restored restored/results new-grades "$fit"
bash restored/analysis/recount-wick.sh restored restored/results new-traces
bash restored/analysis/verify-wick.sh restored new-grades new-traces new-agreement
cmp new-grades/SCORES.sha256 restored/grades/SCORES.sha256
cmp new-traces/recount.sha256 restored/recount/recount.sha256
```

To rerun the four writer arms against the original Wick layout and compare all raw output and scores, invoke the replay recipe with a new destination.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobsuccessor
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-replay "$fit"
```
