# 4418 device stage receipt

Status: host-built and sealed; V6 physical finite, TRAIN fit, and cold replay are `NOT_RUN` at this receipt. The independent reviewer and root-issued release own any later device execution.

The superseded v3 physical finite exited nonzero before loading P4. Its original two-row fixture applied opposite valid gradients through source-exposed and neutral addresses; the old assertion incorrectly expected the first row to remain the winner after the second update. V4 preserves that case as an explicit interference control with exact final winners `[10, 11]` and bank-0 words `slot0=-1, slot16=+1`, and separately proves the isolated source update with the opposite exact words. This was an instrument-fixture correction, not a model or semantic change.

The superseded v4 then reached P4 and refused a source-reader training symbol: the inherited source facade eagerly requested `source_entry_fit`, while 4418 freezes the reader and the deliberately narrow driver allowed only `source_entry_evaluate`. V5 removes the dead fit handle, method, event ABI, and lookup rather than broadening the allowlist. It also binds the registered 670-row capture/readback extents and tests the exact accepted and rejected launch widths.

V5 physical finite then passed. Its fit stopped before training because the strict consumer declared only receipt identity fields and rejected the finite receipt's diagnostic fields. V6 declares and validates the complete actual receipt schema, carries the exact saved V5 receipt as a parse-regression build input, and adds a host-only full release preflight that is also called before the real fit creates a CUDA context.

## Final stage identity

- Wick root: `/mnt/plexpool/uor-r4-corpus/runs/private-4418-source-writer-device-v6.b5dEyES9`
- `members.sha256`: `dd298477bdf50b8160967fb1eb2223cbf4cf13fbb4e2fa927a7c75f7af5820a9` (488 members; strict verification passed)
- `source-closure.sha256`: `17c239bcb5c368af5c8017d05f5531fccdb51e94ef2e828dc7ade6b1eb7bdbfb` (463 source members; strict verification passed)
- `uor-source-writer-device`: `f4f22a046f6fa9149c247211d17904e917bbcc3c19b61b5a97744f05c90949ec`
- Linux executable: x86-64 PIE, dynamically linked only to the normal system runtime and `libcuda.so.1`; the exact undefined imports are retained in `evidence/undefined-imports.txt`.

The stage is copied as a whole. The launcher verifies every listed stage member and the running executable before creating a CUDA context. A release separately authenticates NVIDIA RTX 4090, SM 8.9, and the raw device UUID before loading any embedded module.

## Embedded physical objects

- P4 cubin: `7b12da42688cdd704ca042d1a0d928683ca21178eca124e011b2f58afeffaa74`
- source-entry cubin: `813bf25bd0b453a4e7e7525130b3b99c1192cd444dbc949fdec65bbc8825aef2`
- source-writer cubin: `63cb9db2e9dbd65a030412945b0eee6303cc1aa27acda280516bd11e3a460536`
- lexical BFS: `a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51`

The source-writer CUDA source is `overlay/lexical.cu`; the source-entry source is retained as `upstream/source_entry.cu`. `overlay/p4_cuda.rs` is the project P4 host implementation modified only to accept the already authenticated shared `Arc<CudaContext>`. The P4 cubin is the pre-existing sealed 4414 object and was reproduced byte-identically during 4418 AOT preparation.

## Host build and tests

The final host build used Wick's `rustc 1.93.1` and the already compiled SM89 objects. The recorded commands, from the runner directory, were:

```sh
export CARGO_TARGET_DIR=/tmp/uor-4418-device-final6
cargo test --offline --release --features cuda
cargo build --offline --release --features cuda
```

Seven host tests passed: strict cubin/ELF allowlist, forbidden kernel/launch-shape refusal, repeated original-ID/ordinal/sentinel packing, packet unknown-field/terminal refusal, internal-truth pin refusal, deterministic complete registered schedules, and strict parsing of the exact saved V5 physical-finite receipt. These tests did not initialize CUDA or load the P4 artifact. The exact build/test logs and Cargo tree are in `evidence/`.

The source-writer and source-entry cubins were produced ahead of runtime with CUDA 13.1 `nvcc`, `--cubin`, and `sm_89`; runtime does not need `nvcc`, Cargo, PTX, NVRTC, BLAS, cudarc, or a dense operator library. `evidence/aot-build.log` records the AOT inputs and bindings. The final binary's loaded-module allowlist accepts only the three exact cubin digests above.

The authoritative saved physical receipt is `finite-v5/finite.json`, SHA-256 `5ac58e3c5d48b6774eb41ad8bd6c826c2dccf90f10b9dd3680c10fb5471ab635`. `overlay/v5-finite.json` is the byte-identical compile-time test input required by the isolated runner source tree; it is not a second result or an independently authored receipt. The former redundant `device/fixtures/` copy was removed after byte identity was proven.

## Restore and verify

Restore the final stage byte-for-byte at a canonical private run path, then run:

```sh
cd /mnt/plexpool/uor-r4-corpus/runs/private-4418-source-writer-device-v6.b5dEyES9
sha256sum -c members.sha256
sha256sum -c source-closure.sha256
sha256sum uor-source-writer-device objects/p4.sm_89.cubin \
  objects/source_entry.sm_89.cubin objects/source-writer.sm_89.cubin \
  objects/lexical-bfs.bin
```

For a clean host rebuild, retain the stage's relative layout and run the two Cargo commands above from `docs/loop/tasks/written-state-count-model/codex-4353/runner`. The build script embeds only the sealed P4/source-entry/source-writer cubins and BFS member. A rebuilt executable must be resealed as a new stage; it must not overwrite v6.

## Release sequence

1. `released-writer-finite GO SHA FIT SHA` runs only the independent synthetic physical differential. It verifies source, NoSource, Inconclusive, masked/exposed carry, actual self-fed winners, EOS stop, typed slots, exact Q48 scores, exact signed words, and bound-bundle replay.
2. `released-writer-fit GO SHA FIT SHA` requires the prior finite receipt bound to the same member manifest and raw UUID. It writes four 66,160-byte `UORPW001` bundles plus four 670-row teacher-forced diagnostic tapes.
3. `released-writer-cold GO SHA FIT SHA` is a separate authorization over the 16 registered literal prompts and five arms.

No internal truth path exists on the fit command. The internal packet input is target-blind and used only to authenticate the reserved roster. The cold command verifies the complete stage before CUDA and authenticates fitted bundles through the fit receipt.
