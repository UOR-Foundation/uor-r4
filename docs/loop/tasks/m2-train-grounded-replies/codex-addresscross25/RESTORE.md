# Restore the two address comparisons

The sealed panel, source bindings, executables, raw first/returned attempts, primary grades and independent readback live in the Wick ZFS study. The self-contained archive is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-addresscross-archive`. The package includes the exact D11, tokenizer, two signed predecessor executables, two candidate executables, all user scripts and the target references. The eight model-facing source files are pinned in [source.sha256](source.sha256). Git commit `3c590caf83257f9750c66d5b76d7385d7579fbd0` identifies the complete runtime source. [Build on Wick](../codex-homereleaseaction24/qualification/build-wick.sh) · [Study execution](run-wick.sh)

To verify and extract a fresh copy on Wick, run the following from the archive directory. Set `identity` to the file from this checkout. The extracted D11 and tokenizer can be passed to the extracted client without any access to the training corpus.

```bash
identity=/path/to/checkout/docs/loop/tasks/m2-train-grounded-replies/codex-addresscross25/evidence/archive-identity.sha256
cd /mnt/plexpool/uor-r4-corpus/runs/20261125-codex-addresscross-archive
sha256sum --strict --quiet -c "$identity"
sha256sum --strict --quiet -c archive.sha256
destination=$(mktemp -d -p /mnt/plexpool/uor-r4-corpus/runs addresscross-restore.XXXXXXXX)
zstd -dq -c evidence.tar.zst | tar -C "$destination" -xf -
(cd "$destination" && sha256sum --strict --quiet -c /mnt/plexpool/uor-r4-corpus/runs/20261125-codex-addresscross-archive/files.sha256)
```

The [packager](package-wick.sh) performs that extraction, repeats all 33 primary grades from their raw records, and launches the restored clients on two stop/repeat pairs spanning both declaration orders in all 11 modes. Its replay compares complete traces byte for byte. The [independent audit](audit/README.md) also inspects every raw process against the pre-registered target and physical source rather than reading primary grades.
