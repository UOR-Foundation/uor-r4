# Frozen source rank diagnostic

The reader imports the reviewed 4383 capture parser and original occurrence
mapping. It accepts the exact capture pinned in the fit manifest and reopens
each unchanged Q31 gate artifact by digest. Every ordinary user-content
occurrence contributes its post-commit final-layer carry. The final
assistant-marker carry is the query. The admitted signed Q15 words shift left
eight bits, as in 4383, and recover exactly by right shift. Gates are the
original lossless Q31 artifact. This diagnostic executes no model prefill or
optimizer steps.

The stock sm89 cubin provides `native_q31_read_address` and
`native_q31_first_pick_read`. The supplemental `source_rank_l1` CUDA entry
computes the integer L1 distance from the final stock query to every stock
key. Candidate ordinals remain chronological. Every query/key address word,
distance, and pick/output word must match the portable path. The final
stock pick must also match the latest-position minimum among the distances
and the exact original address from the 4383 incremental replay.
The independent grader rejoins all three arms to the prior source choices.

Each folded lane sums at most `width/16` saturated Q31 words. The entire L1
distance is bounded by `width * 2^32`, at most `2^44`. This keeps every
eligible distance exact as an unsigned integer and in JSON integer readers.
Strict comparison uses the distance. The serving tie rule elects the latest
chronological candidate.

## Build and execute

Run the portable planted fixtures from the repository root.

```sh
unit=docs/loop/tasks/end-to-end-integration/codex-4384/reader
export CARGO_TARGET_DIR="$PWD/local/codex-4384-rank-target"
cargo test --offline --locked --manifest-path "$unit/Cargo.toml"
```

On the CUDA build host, compile and audit the sm89 diagnostic. Reuse the
stock cubin from the 4383 build receipt.

```sh
cargo build --offline --locked --release --features cuda --manifest-path "$unit/Cargo.toml"
nvcc -ptx -std=c++17 -arch=compute_89 "$unit/rank.cu" -o rank.ptx
nvcc -cubin --ptxas-options=-v -arch=compute_89 --gpu-code=sm_89 rank.ptx -o rank.cubin
cuobjdump --dump-sass rank.cubin > rank.sass
awk -f "$unit/audit-sm89.awk" rank.sass
cuobjdump --dump-elf rank.cubin
```

The released runner sets `CUDA_DISABLE_PTX_JIT=1` and
`CUDA_VISIBLE_DEVICES=0` under the exclusive Wick RTX 4090 lease.

```text
source-rank finite STOCK_CUBIN STOCK_SHA RANK_CUBIN RANK_SHA
source-rank score STOCK_CUBIN STOCK_SHA RANK_CUBIN RANK_SHA CAPTURE CAPTURE_SHA FIT_JSON FIT_SHA ARM
```

The finite command checks 18 windows across widths 16, 48 and 512. It
covers strict query reversal, equal distances, the later of two tied sites,
a winning third site despite a strict two-site preference, and distinct
query/key gates. Score emits one deterministic JSONL row per question with
model, head and consumed-prefix digests, the stock selection, and every
original candidate with its physical distance. Supervision and timing stay
outside the trace.
