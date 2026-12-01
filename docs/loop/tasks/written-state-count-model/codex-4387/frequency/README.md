# Nominal TRAIN frequency permutation

[codex] Wick verified the full-file SHA-256 of the pinned Gate0 TRAIN tokens and the exact UORBFY04 checkpoint previously used in the ordinary 4386 client. The utility extracted the count and sort routines byte-for-byte from trainer commit `0e74766ca27b7495cc4199dfa91c26925abeb60d`. It applied the trainer's additive count routine to consecutive chunks of the first **250,000,000 original token positions**, then applied the original frequency sort (descending counts, ascending original ID on ties, BOS pinned to slot 4095). This scans the nominal range used for vocabulary sorting before stage balancing, target masking and optimizer steps.

| Verification | Result |
|---|---:|
| Nominal positions | 250,000,000 |
| BOS positions | 176,672 |
| Out-of-vocabulary positions | 0 |
| Counted non-BOS positions | 249,823,328 |
| Distinct non-BOS original IDs with positive frequency | 4,068 |
| Original-ID mapping entries matched | 4,096 / 4,096 |
| BOS destination slot | 4,095 |

The serialized mapping is 8,192 bytes and hashes to `4bf2f24d61d0493352d880843f224efe7b79796864950f358d68669216256db9`. The encoding is the zero-based slot as u16 little-endian, in ascending original ID order from 0 through 4095, with no header or padding. These bytes are identical to the UORBFY04 v1 field beginning at byte offset 60. Raw permutation bytes and source extracts remain in Wick under `/mnt/plexpool/uor-r4-corpus/runs/codex-4387-frequency.UZQZXbFE`. [Execution receipt](receipt.txt)

## Reproduce

Run from the repository root. Wick needs Rust in its standard Cargo bin directory or `RUSTC` set to the compiler path.

```bash
unit=docs/loop/tasks/written-state-count-model/codex-4387/frequency
build=$(mktemp -d)
bash "$unit/extract.sh" "$build"
remote=$(ssh wick 'umask 077 && mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4387-frequency.XXXXXXXX')
scp -q "$build/trainer_functions.rs" "$unit/verify.rs" "$unit/run-wick.sh" "wick:$remote/"
ssh wick "cd '$remote' && set -o pipefail && bash run-wick.sh 2>&1 | tee receipt.txt"
```

The utility reads original TRAIN IDs and the serialized mapping. This verification involves zero model forward passes and no optimizer updates.
