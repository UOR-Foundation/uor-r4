# [codex] Layer 5 recurrent credit observer

The observer uses the stock banded integer forward and backward from `814b5012eee76def3496ff8a497fef5aa4d53c0e`. It instruments layer index 4 of 6. It leaves the optimizer idle. Both kernels start each lane from fresh zero carry, shift, and gradient buffers. The runner appends the target original ID and sets only its mask byte. The rival ID is metadata for the downstream attribution analysis. Every observation must match the independent, uninstrumented CUDA run on loss, supervised count, all flat gradient words, and all final carry and shift words. Parameter and Adam moment buffers are compared against the initial checkpoint packing after the run.

The patch copies the actual adjoints just before their consumers overwrite them. It snapshots the existing contiguous key, value and query global gradient banks just before and after the stock projection pullbacks. Each launch has one lane and one block, so this difference is that token's exact contribution to those banks under the stock modular signed accumulator. The runner verifies that the wrapping sum across token positions recovers every selected word in the uninstrumented flat gradient. Gradient contributions at a position include all causal paths that reach it. The separate incoming carry and same-token-read words expose which recurrent branches carry a signal. A nonzero write gradient alone does not establish that the gradient is specific to the asked fact.

## Output

Each `rows.jsonl` record preserves the complete input as `probe`, followed by loss, mask, and filenames. `probe.input_ids[t]` is the original ID at token position `t`. Positions include BOS and end at `loss_index`. The appended target is never an observed input position. The mask array uses the model ABI where the label for input position `t` is at `mask[t+1]`.

Each token in `probe-NNNN.adj.i32le` occupies 10 blocks of 1,024 signed little-endian 32-bit words in this order.

1. Carry adjoint arriving from the future token, before adding the current read.
2. Carry adjoint from the current token's read.
3. Adjoint after the write gate on the bound key/value product.
4. Key projection output adjoint after the quaternion tangent pullback.
5. Value projection output adjoint.
6. Query projection output adjoint after the quaternion tangent pullback.
7. Carry adjoint sent to the previous token, with BOS reset applied.
8. Forward Q15 write-gate value, repeated for the four components of each quaternion.
9. Rotation branch adjoint after the keep gate.
10. Carry adjoint to the previous token before applying the BOS reset.

Each token in `probe-NNNN.params.i64le` occupies three banks of 6,144 signed little-endian 64-bit words, ordered key, value, query. Each bank is the 1,024 Q12 diagonal words followed by 5,120 Q15 shear words in the stock packer order. The three banks begin at flat parameter word 10,088,704 on the crossed parent. The runner checks this layout against the stock slice table.

`summary.json` gives dimension, bank widths, row and file mapping, and SHA-256 identities of the parent, driver, two CUDA modules, and optional probe input. An absent summary means the run did not pass its checks. Completed raw directories are hashed separately when sealed.

## Reproduce

Stage the 4409 fitter dependencies and the `814b5012` stock CUDA source and Rust CUDA backend at the same workspace-relative paths. The driver links the stock Rust backend directly. Both cubins are ahead-of-time SM89 builds pinned in `build.rs`. Prepare the observer source by applying this directory's patch to a clean copy of the stock CUDA source.

```sh
export PKM_V4_STOCK_CUDA="$stock/butterfly_kernels_v4.cu"
export PKM_V4_STOCK_BACKEND="$stock/cuda_backend.rs"
export PKM_V4_STOCK_CUBIN="$build/stock.sm89.cubin"
export FACT_CREDIT_CUDA="$build/observer-v2.cu"
export FACT_CREDIT_CUBIN="$build/observer-v2.sm89.cubin"
cp "$PKM_V4_STOCK_CUDA" "$FACT_CREDIT_CUDA"
patch --batch --fuzz=0 "$FACT_CREDIT_CUDA" < "$device/observer.patch"
/usr/local/cuda/bin/nvcc -cubin -arch=sm_89 -O3 -x cu "$FACT_CREDIT_CUDA" -o "$FACT_CREDIT_CUBIN"
cargo build --locked --offline --release --manifest-path "$device/Cargo.toml"

cp "$fitter/audit-stock.sh" "$build/audit-observer.sh"
patch --batch --fuzz=0 "$build/audit-observer.sh" < "$device/audit.patch"
"$fitter/audit-stock.sh" "$PKM_V4_STOCK_CUBIN" "$binary" "$build/audit-stock"
"$build/audit-observer.sh" "$FACT_CREDIT_CUBIN" "$binary" "$build/audit-observer"
```

The observer SASS adds three instruction forms to the 4409 scan. `LDL.LU` is a local load, `UP2UR` moves a uniform predicate into a uniform register, and `UPRMT` permutes bytes through the uniform datapath. [NVIDIA Ada instruction families](https://docs.nvidia.com/cuda/cuda-binary-utilities/index.html#nvidia-ampere-gpu-and-ada-instruction-set)

Acquire Wick's exclusive GPU lock at `/tmp/uor-r4-wick-gpu0.lock` before executing. The executable checks the physical RTX 4090 UUID and requests no PTX JIT. Run actual TRAIN probes only under the unit's FIT and pre-run review.

```sh
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41
export CUDA_DISABLE_PTX_JIT=1
"$binary" finite "$parent" "$build/finite"
"$binary" observe "$parent" "$probes_jsonl" "$build/observe"
```

The qualified Wick build is retained at `/mnt/plexpool/uor-r4-corpus/runs/codex-4410-fact-credit.ywYEEPvn/device`. Driver SHA-256 is `2675adf3e990b387c068c63c99141706751b1ec5ae1c6ed4ed47e528bae17929`. Observer cubin SHA-256 is `169e40d4b6389c89b6976701ed57c213b79119747931d31f1245eb16624df071`. `finite-v2` contains the full signed adjacent, delayed, and zero-mask outputs. On all three, the independent Rust path matched every flat gradient word, the carry and shift words, loss and supervision count. The adjacent and delayed controls reached layer 5 key, value and query at source B. The same delayed history with the label masked had no gradient. The stock and observed machine-code scans accounted for 82,328 and 83,240 SM89 instruction slots with no PTX.
