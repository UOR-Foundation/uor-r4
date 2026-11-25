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


## Reviewed compact result

Use the packet at dataset revision `2e95f7f4ffc563f7569d2883eeb3d19b4ed70cb0` for the reviewed result. It includes the corrected signed-control address description and identifies the five configured stock reader options. Git revision `7f17a6c42d28ea5cced5b3961845542a060b4b31` supplies the packet contents. The three hosted files total 121,119 bytes. [Reviewed result directory](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/2e95f7f4ffc563f7569d2883eeb3d19b4ed70cb0/results/codex/repeated-value-third-release-20261125-852f51f33)

Wick repeated the three-file pinned download, compared the bytes with the originals, extracted the packet, and checked both result manifests. A recursive comparison found every file under `evidence/` identical to the initial packet. The 118,877-byte `measured.tar.zst` has SHA-256 `8cccc1bab3ad1013c52ea8dc26e2614bc2572bd32233856384aff68178c3a470`. The checksum file has SHA-256 `178e2c9d8395e07713a1ea48bdb5f6bdb3f4a1df908f801fc5b541d397da27df`. [Reviewed checksums](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/2e95f7f4ffc563f7569d2883eeb3d19b4ed70cb0/results/codex/repeated-value-third-release-20261125-852f51f33/SHA256SUMS)

## Initial compact result in the private store

The initial packet retained the original panel-receipt wording. The signed control proposed a generated address and the verifier refused it on all 128 cases in both attempts. The selected fallback emitted the ID with no source. The three-file packet occupies 119,979 bytes in the private dataset. The 118,145-byte compressed packet contains the measured study and its ledgers from Git revision `852f51f3340c7dee1782ae5cabbf0de439f21840`, including the supplemental fourth-source readback and the corrected audit filename controls. The full runnable archive and restored binaries stay on Wick. [Pinned result directory](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/a5b4eb114bfd5118dccf35227a70cbce9bbd2d31/results/codex/repeated-value-third-release-20261125-852f51f33)

Wick downloaded all three files at revision `a5b4eb114bfd5118dccf35227a70cbce9bbd2d31`, compared each with its uploaded bytes, extracted the packet and verified both the published result manifest and the supplementary filename-control manifest. The measured archive SHA-256 is `fc80b253eccf73c3cd5a1a58bcb0f8b46cbb6961b52d12d79a87d933d6159008`. The store's checksum file SHA-256 is `59dbb3bd310bd0dd1153f0a67085cb39ff601cf055309473bfbe861b5af6b8bd`. [Store checksums](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/a5b4eb114bfd5118dccf35227a70cbce9bbd2d31/results/codex/repeated-value-third-release-20261125-852f51f33/SHA256SUMS) · [Full Wick archive identity](evidence/archive-identity.sha256)
