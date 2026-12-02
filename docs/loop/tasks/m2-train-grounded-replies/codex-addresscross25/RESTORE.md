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

## Private results store

The [pinned Hugging Face directory](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/cc852c4c843eb0bf83e654c63f399b83d9bc5bc5/results/codex/addresscross-20261125-30a9b8774) holds the compact results. Its four files total 98,147 bytes. `measured.tar.zst` retains the study directory at the original evidence commit `30a9b8774bff082d484cf59d98c2193a1c519c5d`, including every fresh error in both attempts. It is 69,688 bytes with SHA-256 `29cef3102fe85ebd434a380a637b55d2c78ccf24eeb82dc2caff660d6482b941`. The accompanying README distinguishes the two interventions and the real retries. The top-level `repeated-value.tsv` gives both the effective read and the underlying lookup, including the proposed, required and accepted addresses. Its SHA-256 is `b61764b0cfa61d25aa102cd9d2a5052b78ce4d828ec1898040e56221286dda0f`. The complete runnable archive stays on Wick ZFS.

Wick downloaded all four files from revision `cc852c4c843eb0bf83e654c63f399b83d9bc5bc5` into a fresh directory, compared their bytes with the uploaded originals, extracted the measured archive, and verified every member in `evidence/published.sha256`. The pinned `SHA256SUMS` itself has SHA-256 `4a27d8230bbeebb3097f58cd4a72841cf77f3a0ebc0ec7dfb6ac4957a73624b9`. [Store checksums](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/cc852c4c843eb0bf83e654c63f399b83d9bc5bc5/results/codex/addresscross-20261125-30a9b8774/SHA256SUMS)
