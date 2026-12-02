# Restore the repeated-value and third-period study

The full study archive is on Wick ZFS at `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-repeated-value-release-archive`. It contains the frozen panel, every issued raw plain and traced conversation, primary grades, independent audit and reconciliation, compact tables, retired pre-exposure attempts and seals, and the measured tools. The exact D11, codec and signed predecessor executables are under `portable/`. The two candidate executables are under `binaries/`. The archived source, workspace Git-blob list, build commands and logs bind the candidate build. [Panel and signed controls](panel/RECEIPT.md) · [Source hashes](source.sha256)

On Wick, start from this checkout and choose a new destination on ZFS. The restore command needs Bash, GNU coreutils and tar, zstd, jq, and a Linux environment compatible with the archived executables.

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
archive="$runs/20261125-codex-repeated-value-release-archive"
recipe="$PWD/docs/loop/tasks/m2-train-grounded-replies/codex-4259"
destination="$runs/repeated-value-restore-$(date -u +%Y%m%dT%H%M%SZ)"
(cd "$archive" && sha256sum --strict --quiet -c "$recipe/evidence/archive-identity.sha256")
bash "$recipe/package-wick.sh" --verify "$archive" "$destination"
(cd "$destination/readback" && sha256sum --strict --quiet -c readback.sha256)
```

The restore verifies the extracted files, the original pre-exposure dispatch manifest and its members, and the product seals. The archive preserves the registered packager and restore notes at their original paths and carries this revised procedure under `delivery/`. The verifier reruns the primary grader on all 33 streams. Each stream's row and summary JSON must match the archived bytes and their SHA-256 digests. The 1,760 rows cover 11 arms and 160 conversations per arm, with 128 fresh conversations and two cohorts of 16.

It also replays the first fact and first wording in both declaration orders and with both final requests, in all 11 arms. Each of the 44 restored conversations runs plain and traced. The restored client receives the extracted D11, tokenizer, user script and the sealed dispatch choices. Each mode's exit status, stdout and stderr must match its archived capture, and the traced result must also match the original fresh trace replay. All 44 trace records must cover both turns. The readback retains grades, replay outputs and their comparison receipts under `readback/`. An independent restore also compares its receipt manifest with the one produced when the archive was made. [Grader](panel/grade-wick.sh) · [Capture runner](panel/run-wick.sh) · [Packager and verifier](package-wick.sh)

Original paths in historical manifests record what Wick used during the measured run. The verifier checks the same content against files in the extraction, so replay and grading can run with the original experiment and training paths offline. The source snapshot supports a separate rebuild with the pinned Rust toolchain and a populated Cargo registry cache.

## Signed-control readback

The original result was supplemented by a direct recount of the signed recovered controls at the repeated job and fourth-home opening. Both first and retry show 128/128 refused generated job proposals, 128 source-less job entries and 56 home openings with all three words source-less. The source-correct intervention used a genuinely addressed lead on all 64 fourth requests. [Signed raw-word census](evidence/signed-provenance.json) · [Census reader](signed-provenance.jq) · [Controlled fourth-opening census](evidence/fourth-followup.json)


## Verified compact result

The private dataset holds three files at revision `baf7a62e28cd3fdebc0d18e104e6493b13238c24`, totaling 121,797 bytes. The 119,401-byte `measured.tar.zst` contains the checked study, raw-word readback code and compact tables from Git revision `3b93d5176789751a5a4ca3e7ba10ddb83abdbe7f`. The full runnable bundle is on Wick. [Pinned result directory](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/baf7a62e28cd3fdebc0d18e104e6493b13238c24/results/codex/repeated-value-third-release-20261125-852f51f33)

Wick downloaded all three pinned files, compared them with their originals, extracted the packet and verified the published manifest and the supplementary filename controls. Every earlier measured evidence file remained byte-identical, and the added signed-control census matched the separate raw-word readback. The measured packet SHA-256 is `50f457ec7b5df6d7463209f34a06956db3949dce0dba1007c80c5faee6f2ae11`. The checksum file SHA-256 is `4afcb3ddc50709ccd2c3f50be6d400acb3fd21a8267a43e858baa9163e681175`. [Pinned checksums](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/baf7a62e28cd3fdebc0d18e104e6493b13238c24/results/codex/repeated-value-third-release-20261125-852f51f33/SHA256SUMS) · [Wick archive identity](evidence/archive-identity.sha256)
