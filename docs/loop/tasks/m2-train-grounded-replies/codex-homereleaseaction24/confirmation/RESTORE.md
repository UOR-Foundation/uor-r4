# Restore the scoped action confirmation

The first four-arm study and this confirmation have distinct immutable Wick ZFS directories. The [original receipt](../evidence/RESTORE.md) restores the reader that failed the scope probes during review. The new archive contains the signed native anchor, the four-arm study's wording executable, the revised executable, the same D11 and tokenizer, and the inputs and ordinary outputs for this confirmation. The [build-source manifest](source.sha256) identifies the model-facing files. [Measured source](https://github.com/UOR-Foundation/uor-r4/commit/9177ba2db67b243d6a3dbb983e14e00a5291576b)

On Wick, start in a checkout containing this confirmation.

```bash
identity="$(git rev-parse --show-toplevel)/docs/loop/tasks/m2-train-grounded-replies/codex-homereleaseaction24/confirmation/measured/archive-identity.sha256"
cd /mnt/plexpool/uor-r4-corpus/runs/20261125-codex-homerelease-scope-archive
sha256sum --strict --quiet -c "$identity"
sha256sum --strict --quiet -c archive.sha256
target=$(mktemp -d)
zstd -dqc evidence.tar.zst | tar -C "$target" -xf -
(cd "$target" && sha256sum --strict --quiet -c /mnt/plexpool/uor-r4-corpus/runs/20261125-codex-homerelease-scope-archive/files.sha256)
```

The [packaging recipe](package-wick.sh) independently regrades the three scored groups across five arms, regrades the three abstention-only streams, and reruns a matched stop/repeat pair and an exclusion case from the extracted artifacts. The [readback receipt](measured/restore.check) records the number of files and executions verified. The fresh panel and four distinct matched decision families are specified in the [panel receipt](panel/receipt.md).
