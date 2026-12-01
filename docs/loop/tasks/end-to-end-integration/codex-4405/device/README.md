# CUDA carry and shift exchange

The input has eight blind JSONL pair records. Each record supplies one unique pair ID, the two original-ID prefixes including BOS and any shared forced answer opening, and three counts of consumed IDs. The counts are `sham_after` (through the common prefix before the first edit), `splice_after` (through the last edit), and `prompt_len` (through the prompt and before the answer). Preflight checks those positions against the actual token differences and requires a nonempty shared prompt suffix.

The stock evaluator reads each prefix to both cuts. A resumed forward starts from uploaded native state. The state consists of 6 × 1,024 signed i32 Q15 carry words and 6 × 7 × 1,024 signed i32 Q15 shift-history words in the stock layer-major layout. The intervention copies words without conversion. The checkpoint and stock operators remain fixed during the capture.

Each pair has two destination orientations. The `recipient` direction uses `recipient_prefix` as the destination stream. The `donor` direction uses `donor_prefix` as the destination stream. In each orientation, `identity` starts from the destination's edit-cut state. The `carry`, `shift`, and `full` arms substitute the named component or both components from the opposite stream at that cut. The `sham` arm starts from the opposite stream at the pre-edit cut, where the runner first requires byte-identical states, and resumes on the destination stream.

The forced divergence capture consumes the shared answer opening supplied in the prefixes and sweeps the stock fine head across all 64 cells. Coarse scores are stored by cell. Fine scores and election ranks are stored by original ID. Rank 0 is ineligible BOS. The rank orders cells by descending coarse score with ascending cell as tie break. Within a cell it orders by descending fine score with ascending physical slot as tie break. The instrument checks that rank 1 is the stock election.

Every arm also branches at the end of the ordinary prompt, with no answer IDs supplied. Subsequent steps feed only the model's emitted IDs through the resumed native transition. EOS is recorded if elected, with a maximum of 32 emissions. `generated_states[i]` is the physical state associated with the proposal `generated[i]`, before that proposal is consumed. Each fingerprint hashes all state words for its component in signed i32 little-endian order.

The capture checks resumed identity, full and sham against unsplit stock forward on both the ordinary opening and the forced divergence. It compares state words and winner. Full and sham must also reproduce the matching identity's whole forced score sweep and every self-fed ID and state fingerprint. A separate portable replay can verify the score sweep and trajectory for all arms.

## Rebuild and run

Use the dependency staging tree and Claude evaluator pin from the 4404 device recipe, with the shared 4404 device contract source present. Copy this crate into the same relative directory in the staging tree. The generator checks the full upstream CUDA source digest before editing its entry reset and adding an optional score sweep. The model transition and election use the stock implementation.

```sh
unit=docs/loop/tasks/end-to-end-integration/codex-4405/device
trainer=docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4
export CARGO_TARGET_DIR="$build/target"
cargo test --release --locked --offline --manifest-path "$stage/$unit/Cargo.toml"
cargo build --release --locked --offline --manifest-path "$stage/$unit/Cargo.toml"
driver="$CARGO_TARGET_DIR/release/v4-banded-state-splice"
stock="$stage/$trainer/src/butterfly_kernels_v4.cu"
"$driver" generate "$stock" "$build/splice.cu"
nvcc -cubin -arch=sm_89 -O3 -x cu "$build/splice.cu" -o "$build/splice.sm89.cubin"
cuobjdump --list-elf "$build/splice.sm89.cubin"
cuobjdump --list-ptx "$build/splice.sm89.cubin"
sha256sum "$driver" "$stock" "$build/splice.cu" "$build/stock.sm89.cubin" "$build/splice.sm89.cubin"
```

Use the authenticated original stock SM89 cubin or rebuild it from the same pinned stock evaluator. Authenticate a GO of schema `uor-r4.4405-eval/1` with `driver_sha256`, `gpu_uuid`, `projection_sha256`, `stock_sha256`, and `splice_sha256`. Preflight checks all pins and parses the input while leaving CUDA unopened. Capture requires the released GPU UUID in `CUDA_VISIBLE_DEVICES`, both JIT disable variables set to `1`, both force-JIT variables unset, and the shared GPU lock held by the calling process.

```text
v4-banded-state-splice preflight GO GO_SHA REQUESTS {band0,band1} ARTIFACT STOCK_CUBIN SPLICE_CUBIN
v4-banded-state-splice capture GO GO_SHA REQUESTS {band0,band1} ARTIFACT STOCK_CUBIN SPLICE_CUBIN NEW_OUTPUT
```

The output is one JSON record per invocation, of schema `uor-r4.4405-state-splice/1`, with rows keyed by pair `id`, `direction`, and `arm`.
