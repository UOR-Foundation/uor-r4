# Reproduce the home-release comparison

The original Wick ZFS run is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-posthomerelease`. It uses the D11, tokenizer, requested-role process, original copy writer and live first-release selection recorded in the previous unit. [Predecessor and restore instructions](../../codex-stmtrelease24/evidence/RESTORE.md)

The archive contains the raw inputs, ordinary stock replies, expected tokens, original address maps, physical writer traces, independently authored graders, release-source reconstruction and a portable tokenizer. To reproduce both graders, download `evidence.tar.zst` and `SHA256SUMS` to the same directory. Run the following in that directory on a host with GNU tar, zstd and jq. Each output directory must be new.

```sh
sha256sum --strict -c SHA256SUMS
mkdir restored
tar --zstd -xf evidence.tar.zst -C restored
bash restored/analysis/offline.sh restored checked
```

On Wick, the four-arm replay starts independent writer processes and verifies the unchanged saved outputs for every item, pass and arm. Use the detached FIT digest recorded in the report and the frozen tokenizer below.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-posthomerelease
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-replay "$fit" "$r/verification/tokenizer.json"
```

The blind input has only the row ID and the real prompt token IDs. The original job and home intervals are in `spans.json` and the first home instruction is in `first-home.json`. The controlled arms receive a distinct stop/repeat-job sidecar. Native receives the first instruction and both spans. The separate stock client receives the original two user strings. [Capture procedure](../capture/README.md)
