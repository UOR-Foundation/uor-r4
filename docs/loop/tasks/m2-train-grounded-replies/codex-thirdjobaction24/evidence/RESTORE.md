# Restore the paired third-job release experiment

The report pins the dataset revision, archive SHA-256 and pre-dispatch FIT digest. Wick keeps originals under `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-thirdjobaction`. Download the archive and its checksum from the report's revision. With GNU tar, zstd and jq, run the following using a fresh output directory and the FIT digest from the report.

```sh
sha256sum --strict -c SHA256SUMS
mkdir restored
tar --zstd -xf evidence.tar.zst -C restored
bash restored/grade/grade-offline.sh restored restored/results new-grades "$fit"
bash restored/analysis/recount-wick.sh restored restored/results new-traces
bash restored/analysis/verify-wick.sh restored new-grades new-traces new-agreement
bash restored/analysis/same-action-wick.sh restored restored/results new-same-action
jq -e -f restored/grade/supplement/stock-terminal.jq new-grades/rows.json > new-stock.json
cmp new-grades/SCORES.sha256 restored/grades/SCORES.sha256
cmp new-traces/recount.sha256 restored/recount/recount.sha256
cmp new-same-action/same-action.sha256 restored/verification/same-action/same-action.sha256
cmp new-stock.json restored/grade/supplement/stock-terminal.json
```

The four raw streams hold a fresh run of the predecessor, its observed native equivalent and both constant actions on every reached prompt. In `new-traces/rows.json` each prompt has its native, instruction-correct and swapped first attempt and returned reply. Each raw result retains all attempts, complete emitted steps and source addresses. The files `new-traces/{native,correct,swapped}.json` give the third period, release, next two opener tokens, home value and final EOS for each reply.

For an executable replay from the original Wick directory and its pinned predecessors, choose a new output directory.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-thirdjobaction
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-replay "$fit"
```

The [original-job comparison](../../codex-jobvalueentry24/evidence/RESTORE.md) provides the preceding serving recipe and its pinned dependencies.

To recheck the later Ladder decisions from the archive, use the archived observer outputs for the 64 actual prefixes. The Wick recipe can also load the pinned D11 and rerun the observer. [Observer recipe and artifact pins](late-lookup/README.md)

```sh
(cd restored/late-lookup/readback && sha256sum --strict -c CHECKS.sha256)
jq --slurpfile observed restored/late-lookup/readback/reader.json \
  -f restored/late-lookup/recipe/enrich.jq restored/late-lookup/readback/raw-prefixes.json > new-sites.json
jq -f restored/late-lookup/recipe/summarize.jq new-sites.json > new-lookup-summary.json
cmp new-sites.json restored/late-lookup/readback/sites.json
cmp new-lookup-summary.json restored/late-lookup/readback/summary.json
```
