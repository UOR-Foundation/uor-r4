# Frozen V4 physical replay

This verification adapter accepts a JSON array of serialized ordinary prompt IDs, including the leading BOS (0). Use the exact prefix from the ordinary client's V4 trace. The adapter pins the frozen D512/L10 model hash and requires the SHA-256 of the audited AOT cubin. Its cubin ABI and packed weights come from the unmodified antigravity-7 source. The published audit covers SM120. A replay on SM89 requires its own reviewed and audited SM89 cubin.

```sh
cargo run --release --locked --manifest-path docs/loop/tasks/end-to-end-integration/codex-4386/replay/Cargo.toml -- \
  CHECKPOINT AUDITED_CUBIN AUDITED_CUBIN_SHA256 PREFIX_JSON CAP
```

The adapter writes one JSON object to stdout. Compare `prefix`, `emitted`, `stop`, and `state_boundaries` with the client. `emitted` includes a selected EOS (1) but EOS never feeds the model. A cap commits the last content ID. There is one boundary after prefill and one after each committed content token. Carry hashes use layer and coordinate order. History hashes use layer, tap, and coordinate order with the newest row first. Each coordinate contributes its signed 32-bit little-endian bytes. The adapter accepts up to 4,096 prompt IDs and an output cap of 1 to 256.

At each boundary the unmodified device eval kernel runs the whole committed prefix from zero and scores only an appended dummy EOS target. The kernel never feeds that target. Its greedy output supplies the next proposal. CUDA recomputes earlier transitions at every boundary, which makes this a verification oracle with quadratic replay cost. The ordinary client owns role serialization, tokenizer binding, and output byte decoding.

## Wick SM89 build receipt

The isolated ZFS root is `/mnt/plexpool/uor-r4-corpus/runs/codex-4386-sm89.oZoICkiQ`. The compiler and object dumper were CUDA 13.1 V13.1.115, build 37061995_0. Both were invoked from `/usr/local/cuda/bin`. No GPU context was opened.

| Member | SHA-256 |
| --- | --- |
| `butterfly_kernels_v4.cu` | `ed9a17640948e0d5e96aafe13a1d82650dc266a7dc9d56d5fc23c160fbcb0d69` |
| `butterfly_kernels_v4.sm_89.cubin` | `1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5` |
| `published-gate1-audit.py` | `929a9c9e1c8ab636b85f4b6b30fe4360a8229f2a88597096463c63bc0fcaff1b` |
| `gate1_audit.json` | `ae38ede9a81d9214ed0c40852c3881bffe6a14036425ed3989042f194ff9daf1` |
| `SHA256SUMS` | `065ddd58e268193f27901c3b7ab4b8f8ccfb8605142a8e457a7c698f903ae783` |

Both the CUDA source and the audit body came from the antigravity-7 main merge `67ab3ca40e931870a86c00ed6fed7c518bc9939a`. Extract the audit body between the Gate 1 Python heredoc markers in its `dispatch.sh`. Inside a new staging directory, repeat the original build flags and audit on the same toolchain.

```sh
nvcc -cubin -arch=sm_89 -O3 -x cu butterfly_kernels_v4.cu -o butterfly_kernels_v4.sm_89.cubin
nvcc -ptx -arch=sm_89 -O3 -x cu butterfly_kernels_v4.cu -o butterfly_kernels_v4.sm_89.ptx
cuobjdump --dump-sass butterfly_kernels_v4.sm_89.cubin > butterfly_kernels_v4.sm_89.sass
cuobjdump --dump-resource-usage butterfly_kernels_v4.sm_89.cubin > butterfly_kernels_v4.sm_89.res
python3 published-gate1-audit.py butterfly_kernels_v4.sm_89.ptx butterfly_kernels_v4.sm_89.sass \
  butterfly_kernels_v4.sm_89.res butterfly_kernels_v4.sm_89.cubin gate1_audit.json 89
```

All three required kernel symbols were present. The audit found zero floating-point, integer division, or MMA matches in PTX and zero floating-point or MMA matches in SASS. The SM120 `HFMA2` move-pattern exception applied to zero instructions on SM89. Static shared memory for eval, training, and optimizer kernels was 34,348, 46,512, and 0 bytes respectively, within the 49,152-byte limit. All 12 listed checksums verified.
