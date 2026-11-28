# Guarded finite paired-opening update

The wrapper builds against the original Rust CUDA driver source and the SHA-pinned #4364 patch. The build embeds the existing strongest-rival sm_89 cubin identified by `9b8185fd00e3d7896569476b1160102dc0305ddc24fe29d63cb0bd231113d533`. Set `UOR_PRIOR_OPENING_CUBIN` to those bytes. Build the paired cubin with the recipe in [the kernel directory](../kernel/).

```sh
UOR_PRIOR_OPENING_CUBIN=/absolute/path/to/legacy.sm89.cubin \
  cargo build --locked --release --features cuda

CUDA_DISABLE_PTX_JIT=1 target/release/guarded-paired-opening-update finite \
  PARENT_UORBFY03 paired.sm89.cubin \
  889aafbd184105c1da5957ebd8050290a24d25fb0ccec1a3092ab5edd88cc0ac
```

The finite run uses the pinned step-3333 native parent and two short synthetic rows. The existing physical writer and the saved training pre-head state authenticate the ordinary integer replay. The new kernel checks both opening score words and the expected row, epoch, position, token and groups before staging the paired gradient. The Rust guard requires one accepted visit per row, the declared exposure, unchanged strongest-rival trace, and exact saturation expectations. Each attempt owns separate device gradient storage. AdamW consumes a validated handle bound to the engine and step used by the fixture.

The zero-gain run compares its full gradient, updated weights, both optimizer moments and serialized checkpoint to #4364's strongest-rival-only update. The fixture separately checks refusal without changing committed state, inactive hinge, saturation and the registered active gain with zero clips. The directional assertion is that the reloaded active reciprocal gap exceeds the reloaded zero-gain gap. The report also records ordinary group and fine elections, emitted IDs and reference IDs. The training-side PKM slots are outside this ABI. This executable has only a finite entry point.

## Preserve and verify the finite checkpoints

The supplemental finite command opens a fresh private directory and saves the actual serialized `zero.uorbfy03` and `active.uorbfy03`. It compares both file hashes to the first physical receipt, then deserializes the stored bytes and reads the opening choices and gaps through new physical engines. Existing paths are refused. A separate process can reopen and check the same files without an optimizer update.

```sh
CUDA_DISABLE_PTX_JIT=1 target/release/guarded-paired-opening-update finite-export \
  PARENT_UORBFY03 paired.sm89.cubin \
  889aafbd184105c1da5957ebd8050290a24d25fb0ccec1a3092ab5edd88cc0ac \
  NEW_PRIVATE_DIR

CUDA_DISABLE_PTX_JIT=1 target/release/guarded-paired-opening-update verify-export \
  PARENT_UORBFY03 NEW_PRIVATE_DIR
```
