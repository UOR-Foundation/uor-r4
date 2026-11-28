# Native V3 release action

The action input is the finalized last-layer carry after the ordinary V3 transition consumes the last copied source ID. The step-3422 zero checkpoint has SHA-256 `16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add`. The feature is the 512 signed raw Q15 words in layer order. V3's `round_shift_q15` clips each persistent carry word to ±2²². The probe reads all 512 words directly. It does not write V3 carry, shifts, memory, token IDs or checkpoint parameters. The caller authenticates the source occurrence and resolves the elected action to its original EOS or successor ID.

The device fits two integer centroids from labeled TRAIN rows. A class center is the componentwise signed 64-bit sum divided by its class cardinality with truncation toward zero. It is a closed-form fit without gradients, random draws or optimizer state. The written words retain the input scale. The device and portable Rust score minimize the sum of absolute raw-word differences. The maximum distance is 2³², so both implementations accumulate in 64 bits. Codes 0, 1 and 2 mean EOS, advance and abstain on an exact tie. The existing [point-key L1](../../../../../../crates/uor-r4-integer/src/stack/point_key.rs) and [signed prototype learner](../../../m2-train-grounded-replies/codex-4288/learner/README.md) use related Manhattan reads with different coordinate types or input constructions. The V3 read uses the dedicated [portable integer operator](../../../../../../crates/uor-r4-native-vector/src/release_action.rs), with a differential against the independent CUDA backend in [release_head.cu](release_head.cu). Action parity compares both exact distances on each input carry and the action; end-to-end parity also verifies the capture and committed original ID in the ordinary client.

## Artifact and row formats

The `UORREL01` schema stores exactly 4,188 bytes. Multibyte integers are little-endian.

| Byte offset | Type | Field |
|---:|---|---|
| 0 | 8 ASCII bytes | Magic `UORREL01` |
| 8 | u32 | Schema version 1 |
| 12 | u32 | Carry width 512 |
| 16 | u32 | Frozen V3 checkpoint step 3422 |
| 20 | 32 bytes | Raw SHA-256 of frozen V3 checkpoint |
| 52 | 32 bytes | Raw SHA-256 of the exact TRAIN input |
| 84 | u32 × 2 | EOS and advance TRAIN counts, both positive |
| 92 | i32 × 1024 | EOS prototype then advance prototype, each in carry order |

Each headerless TRAIN row is `row_id class c0 ... c511` and each headerless score input row is `row_id c0 ... c511`. Use LF-terminated rows with space or tab separation, u64 decimal IDs unique within each file and i32 decimal coordinates within the V3 carry range. Duplicate IDs, missed or extra fields, empty files, invalid words and over 65,536 rows are rejected. Fit rejects a missing action class. SHA-256 pins are verified on the exact input bytes before GPU execution. Fit opens only TRAIN. Score opens a cold serialized head and an unlabeled feature file. Output preserves order as `row_id<TAB>eos_distance<TAB>advance_distance<TAB>action`. The launch owns the immutable model and head checksums. The CUDA and portable Rust readers check the supplied model digest against the embedded model digest. Fit and score require new output paths.

## Build and finite witness

Build ahead of time on Wick with the CUDA 13.1 toolchain and OpenSSL libcrypto headers.

```sh
/usr/local/cuda/bin/nvcc -std=c++17 -O3 -gencode arch=compute_89,code=sm_89 \
    release_head.cu -lcrypto -o release-head-cuda
/usr/local/cuda/bin/cuobjdump -lelf release-head-cuda
/usr/local/cuda/bin/cuobjdump -lptx release-head-cuda
```

Check the finite witness against hand-derived artifact bytes and output before research dispatch. Build the witness from the repository root against the same portable Rust operator used by the client.

```sh
head_sources=docs/loop/tasks/end-to-end-integration/codex-4376/head
head_build=local/codex/release-head-4376
CARGO_TARGET_DIR="$head_build/rust" cargo build --locked -p uor-r4-native-vector --no-default-features
rustc --edition=2021 -D warnings \
    --extern "uor_r4_native_vector=$head_build/rust/debug/libuor_r4_native_vector.rlib" \
    "$head_sources/witness.rs" -o "$head_build/witness"
"$head_build/witness" fixture "$head_build/finite-new"
```

On the leased Wick GPU, with the AOT executable on the command path, run in the fresh fixture directory.

```sh
model=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
train_pin=$(sha256sum train.tsv | cut -d ' ' -f 1)
eval_pin=$(sha256sum eval.tsv | cut -d ' ' -f 1)
release-head-cuda fit "$model" "$train_pin" train.tsv head.bin
release-head-cuda score "$model" "$eval_pin" head.bin eval.tsv cuda.tsv
cmp expected.tsv cuda.tsv
witness verify-fixture "$model" "$train_pin" head.bin
witness parity "$model" head.bin eval.tsv cuda.tsv
```

On 2026-11-28 the finite Wick run used the RTX 4090 under the shared exclusive lock with no active compute PID. The binary had two sm_89 cubins, no PTX, and SHA-256 `8ae0568852ab451ad41ca4db77e7316fafe607f42c4b45922703daacddafe5d9`. Fitting four rows produced the exact hand-derived header and 1,024 coordinates. The first coordinate exercises signed truncation of ±3.5. The three evaluation rows reproduced every EOS, advance and tie result and both distances in CUDA and Rust. The largest distance observed was 4,286,578,694. Fit and score wall times were 0.12 and 0.11 seconds including process and CUDA startup. Wrong input digests, a mismatched model digest and an extra class field in score input were refused before creating an output. This finite test verifies the action instrument.
