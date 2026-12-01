# Final V4 product-key read capture

The crossed-facts parent is a 21,734,468-byte UORBFY04 v1 checkpoint with SHA-256
`0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b`.
Its header specifies vocabulary 4096, width 1024, six layers, four ReGLU
branches, eight product-key heads with sixteen subkeys each, and carry band 1.
The original source at `814b5012eee76def3496ff8a497fef5aa4d53c0e` invokes the
product-key reader in every layer. Its final read joins the rotary and ReGLU
residuals before final normalization and the two output heads. The ordinary
`uor-chat --butterfly-v4` command binds the checkpoint before preparing that
transition.

The CUDA observer adds read-only writes to the original evaluator source. For
the final consumed token, it saves each layer and head's ordered top-four slots,
raw Q15 scores and Q15 weights. It saves the last layer's query, post-rotor
and ReGLU residuals, PKM read, combined pre-normalization residual and both
projected heads as raw i32 vectors. An original-ID EOS sentinel after the
history selects this boundary and is never consumed. A separate launch of the
unaltered cubin must match the complete raw carry and shift state, original-ID
winner and sentinel mass. The portable observer checks every route and vector
against both the Rust training reference forward and prepared serving forward.
Their raw carry/shift words and token counters are compared before hashing.
Case-grade inputs and ordinary model rollouts use their own release commands.

## Rebuild pinned instrument

Use the locked Rust crate from this directory and the pinned native-vector
tree. The native-vector manifest used for the sealed build comes from
`1021ffa9ed706e2d55ac139b9f0e7e2967266bf6`. Use a private source directory
with the repository-relative layout preserved. The patch is only for the
instrument build.

```sh
source=814b5012eee76def3496ff8a497fef5aa4d53c0e
unit=docs/loop/tasks/end-to-end-integration/codex-4409/capture

git archive "$source" crates/uor-r4-native-vector third_party/cudarc-0.19.10 \
  | tar -xf - -C "$STAGE"
git show 1021ffa9ed706e2d55ac139b9f0e7e2967266bf6:crates/uor-r4-native-vector/Cargo.toml \
  > "$STAGE/crates/uor-r4-native-vector/Cargo.toml"
git show "$source:docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/butterfly_kernels_v4.cu" \
  > "$STAGE/stock.cu"
mkdir -p "$STAGE/$unit"
cp -R "$unit/." "$STAGE/$unit/"
patch -d "$STAGE" -p1 < "$unit/portable.patch"

cd "$STAGE"
CARGO_TARGET_DIR="$STAGE/target" cargo build --release --locked \
  --manifest-path "$unit/Cargo.toml" --features portable,cuda
driver="$STAGE/target/release/v4-tail-pkm-capture"
"$driver" generate stock.cu tail-pkm.cu
/usr/local/cuda/bin/nvcc -cubin -arch=sm_89 -O3 -x cu tail-pkm.cu -o tail-pkm.sm89.cubin
bash "$unit/scan.sh" "$STOCK_CUBIN" stock stock-scan
bash "$unit/scan.sh" tail-pkm.sm89.cubin observer observer-scan
```

The checked toolchain was rustc 1.97.1 and CUDA 13.1.115. The exact executable
was reproduced under the original staged source root using a fresh target.
Its SHA-256 is
`995ed127911cc632c2a0ea89794f88530dc8a96d68100c2677727c9da7c2a265`.
The original CUDA source, generated observer source, stock cubin and observer
cubin SHA-256 digests are respectively

```text
d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181
e968fc5e5de87dcfccf9defeef5fc150ab009729a3adab91f9c507846b5763b2
35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47
aa20a93132cf10798032a664fbb736be6c9ce5aad36a287ec305a80f31e46d58
```

The scan decodes the complete executable sections and refuses unknown opcode
forms. The stock has 82,328 allowed instruction slots across three sections
and the observer has 20,832 in one section. Both load native SM89 code.

## Reproduce the finite witnesses

`finite-wick.sh` holds the Wick GPU lock and uses the dedicated SM89 RTX 4090
with CUDA JIT disabled. It observes the synthetic prefix `[0,18,42]` in the
parent, a selected-value perturbation, an equally sized unselected-value
perturbation and a reencoded copy of the selected child. It separately compares
physical and portable state at the fitted synthetic fixture's 15 original-ID
boundaries for the parent and the cold optimizer child.

```sh
bash "$unit/finite-wick.sh" "$driver" "$STOCK_CUBIN" "$OBSERVER_CUBIN" \
  "$WEIGHT_AUDIT" "$PARENT" "$FITTER_FINITE" "$NEW_FINITE"
bash "$unit/fit-support.sh" "$NEW_FINITE" "$FITTER_FINITE"
```

The selected perturbation changed all 128 words of head zero's read and the
combined pre-normalization residual, then 1,019 coarse and 1,021 fine head
words. Routes, carry, shift history and both non-PKM residual terms matched.
The original-ID winner was 16 before and after the synthetic perturbation. The
unselected perturbation reproduced the parent capture exactly. The reencoded
selected child reproduced the first selected capture exactly.

For the synthetic optimizer witness, the routes with positive raw scores
cover 55 key-A and 71 key-B rows, and the routes with nonzero Q15 weight cover
225 value rows. Nonzero gradients reach 55, 70 and 209 rows respectively.
Effective updates reach 55, 69 and 196 rows, all within the matching observed
support. The cold child changes ordered slots on 7 of 15 histories and final
route scores or weights and PKM reads on 15 of 15. All 15 original-ID winners
remain. The protected earlier routes, recurrent state, query and non-PKM
residual terms match the parent. These are finite instrument checks.

Wick custody is `/mnt/plexpool/uor-r4-corpus/runs/codex-4409-pkm-capture.Lvr3vszW`.
The finite member manifest SHA-256 is
`409e87fec3e62b98be5bf6eb0d58337a87238dc7bf5eadcdb0bbc46c4c6759e1`,
and the independent optimizer support report SHA-256 is
`fd15f16869184d542297b82d406efff705eb977e28222f804e7ca716e7d4efd6`.
