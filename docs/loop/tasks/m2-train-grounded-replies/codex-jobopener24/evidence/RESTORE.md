# Restore the opener experiment

Wick keeps the run at `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobopener`. The previous unit supplies the sealed D11, tokenizer, reader, original job/home path and verified EOS. [Prior state and restore instructions](../../codex-posthomeeos24/evidence/RESTORE.md)

To regrade the portable archive, download `evidence.tar.zst` and `SHA256SUMS` from the store revision in the report. Run these commands from the download directory on a host with GNU tar, zstd and jq. Set `fit` to the detached FIT digest in the report and use new output directories.

```sh
sha256sum --strict -c SHA256SUMS
mkdir restored
tar --zstd -xf evidence.tar.zst -C restored
bash restored/grade/grade-offline.sh restored restored/results scored "$fit"
cmp scored/SCORES.sha256 restored/grades/SCORES.sha256
bash restored/analysis/recount-wick.sh restored restored/results recounted
cmp recounted/recount.sha256 restored/recount/recount.sha256
```

To reload the writer and execute the same four primary arms on Wick, run the following with the original directory layout and a new replay destination.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobopener
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-replay "$fit"
```

The blind packet contains the real prompt and opaque row ID. Source intervals, the shared pending state and the wrong opener position are separate inputs. Successor IDs and target replies are confined to the scoring references. The trace recount rebuilds the answer and all copied periods from the original prompt and reads the selected sources directly from the writer's raw words. [Panel construction and ordinary stock replay](../capture/README.md)
