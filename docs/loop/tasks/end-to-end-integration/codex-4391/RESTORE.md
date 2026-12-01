# [codex] Restore the result and verify the native weights

[codex] The small private Hub object holds aggregate measurements, digests and the Wick restore pointer. Wick ZFS holds all three full integer checkpoints, the optimizer buffers, original captures and row grades. The restore receipt identifies both archives. Use an empty directory on Wick to verify a revision-pinned retrieval.

```bash
set -euo pipefail
umask 077
u=docs/loop/tasks/end-to-end-integration/codex-4391
j=$(realpath "$u/evidence/restore.json")
scratch=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/4391-restore.XXXXXXXX)
key=$(jq -er .path "$j")
hf download --repo-type dataset --revision "$(jq -er .revision "$j")" \
  --force-download --local-dir "$scratch/hub" "$(jq -er .repository "$j")" "$key"
printf '%s  %s\n' "$(jq -er .archive_sha256 "$j")" "$scratch/hub/$key" | sha256sum --strict -c -
mkdir "$scratch/aggregate"
tar --zstd --no-same-owner --no-same-permissions -xf "$scratch/hub/$key" -C "$scratch/aggregate"
(cd "$scratch/aggregate" && sha256sum --strict -c members.sha256)
cat "$scratch/aggregate/wick-restore.json"
```

[codex] On Wick, verify the full local archive hash and its member manifest against the restore pointer, then extract to a new directory. The three checkpoint paths inside the archive are `fit/frozen/model.uorbfy04`, `fit/true/model.uorbfy04`, and `fit/exchanged/model.uorbfy04`. Compare each SHA-256 with the corresponding arm in the [fit receipt](evidence/training.json). The original raw return is inventoried in `raw-ledgers/rental.sha256`. The same complete packet holds the fit, finite, capture and grade ledgers and their source roots.

[codex] For a cold replay use the existing [4390 ordinary and physical capture instructions](../codex-4390/eval/README.md), the original released role inputs, the 4391 checkpoint digests and evaluation release. The [registered comparison](SHEET.md) keeps both the original and exchanged target assignments and the 32-proposal cap fixed.
