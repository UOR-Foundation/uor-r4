# First-opening replay

The reader takes the eight registered crossed prefixes. It verifies the complete input SHA-256, the original sm_89 replay cubin and the active step-3334 UORBFY03 checkpoint before creating a CUDA context. Run the existing #4366 historical serving calibration on the same physical device ahead of the crossed replay. The independent cold CLI check uses the structured role messages from the registered input.

```sh
factorial-reader --check-input prompts.jsonl
CUDA_DISABLE_PTX_JIT=1 factorial-reader prompts.jsonl serving.sm89.cubin active.uorbfy03 /path/to/new-output
bash compare-originals.sh /path/to/new-output/rows.jsonl /path/to/4366/rows.jsonl
```

Each CUDA prefix starts with a fresh native state. The native Rust oracle replays the same prefix independently. The reader compares carry, time shifts and token count before the opening step. At the opening it also compares the output hidden words, all 64 coarse scores, PKM slots, elected group and fine slot, and token ID. The first and duplicate CUDA launches use token zero as both ABI diagnostics. After the blind token is emitted, a separate launch uses that emitted token to collect the entire elected group's fine vector. The reader compares its transition to the blind one and compares all 64 fine scores and stable election to the native oracle.

The reader uses source opening IDs only after the blind replay. They identify A and B groups for reporting. The strongest third group excludes both source groups. The strongest third group and elected group use lower group index on equal scores. The rows retain all tied maxima and the underlying score words. The report binds the device UUID, registered input, checkpoint, cubin and row hashes.

The original-row comparison joins on the complete little-endian prefix SHA-256. It checks all 64 coarse scores and all 64 elected fine scores, the elected slots, emitted token ID, checkpoint and source IDs for each of the four original prompts. It refuses a mismatch in any checked field. Hybrid rows are observations of the interventions.
