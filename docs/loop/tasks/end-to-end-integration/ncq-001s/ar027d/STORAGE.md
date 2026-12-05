# Wick research storage architecture (December 5, 2026)

Verified physical layout: 1 TB Ubuntu Samsung 970 EVO Plus at /; Samsung 9100 PRO 2 TB as independent ZFS pool nvme2tb at /mnt/nvme2tb; mirrored Plexpool (~51 TiB) at /mnt/plexpool. The NVMe is **not** an L2ARC/SLOG/special vdev of Plexpool. /tmp is separate quota-enabled 30 GiB RAM tmpfs and caused Rust Disk quota exceeded; do not build R4 into /tmp.

Created dataset nvme2tb/r4-research, mounted /mnt/nvme2tb/r4-research, 900 GiB quota, compression=lz4, atime=off, owned by callard. Directories: worktrees, cargo-target, cargo-home, tmp, checkpoints, datasets, run-logs. /tmp override is 0700.

On Wick, `source /mnt/nvme2tb/r4-research/env.sh` exports TMPDIR, CARGO_TARGET_DIR, CARGO_HOME and CARGO_BUILD_JOBS=2 for bounded local work; this is not a system-wide environment change. Existing Cargo registry was copied for offline builds, without deleting old copies. AR027d analytic sparse worktree and distinct compiled native binary are on NVMe. The baseline checkout is preserved on Plexpool until GitHub integration and verified retirement.

Pinned AR027d UORBFY04 21 MB model and tokenizer are stored on fast NVMe in checkpoints/frozen and datasets/ar027d and on mirrored Plexpool at /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch/ar027d-frozen-inputs, with matching SHA256s. Raw experimental JSONL/provenance/checksums are stored under run-logs and copied and compared to mirrored Plexpool. GitHub stores code, reproducibility instructions and the small independent audit, not unbounded build output or bulk model binaries.

nvme2tb/r4-research itself has **no disk redundancy**. Never delete an original source, checkpoint, run receipt or worktree without verifying its destination and GitHub remote commit; keep the mirrored archive. Do not run zpool upgrade or change existing nvme2tb/downloads, staging, or media datasets.
