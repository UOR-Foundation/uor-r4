# Private Wick source and build feasibility

The stock 4410/4411 source, backend and cubin are authenticated by stock.sha256. The stock source is from 814b5012eee76def3496ff8a497fef5aa4d53c0e. The patch adds a separate training symbol and two trailing arguments. It changes the destination of the existing K and V parameter-gradient writes on zero-based layer 4 and selected source input times. This stage used no CUDA context, model execution or GPU launch.

## ABI and propagation

- Symbol bfy_v4_omit_kv_fwd_bwd_kernel preserves the 28-argument stock order and appends the omission mask and writable sink. The distinct training symbol requires an explicit new caller.
- The source mask is u8[B,stride_tok], row-major, indexed at b*stride_tok+t. The stock backward loop visits source input t from tok_len[b]-2 through zero. The caller supplies binary bytes and leaves inactive positions zero. The separately passed ordinary response mask still governs supervision at t+1.
- The sink is i64[B,2,dob_sz], contiguous K then V within each lane. It must be zeroed for every launch, correctly aligned and disjoint from grads and all other kernel buffers. Each block owns one lane and its two private destinations. Closure can compare the sink independently for every lane.
- The stock layout sets dob_sz=dim+stages*(dim/2). D1024 with ten stages therefore uses 6,144 signed words per bank, 12,288 words or 98,304 bytes per lane and 393,216 bytes for four lanes. The mask adds B*stride_tok bytes, 96 bytes for the staged synthetic shape.
- In stock.cu lines 566–594, g_dob_base is divided into diagonal and lifting-shear destinations and passed only to modular atomic additions on int64_t words. In lines 428–477 the lifting helper uses weights and activations to compute its adjoints and writes g_shears through the same atomic helper. The caller retains the same weights, dy, y, shared accumulator, and accumulation order. Q, rotor, the shared attention input, and other parameter gradients keep their stock pointers. Forward, readout, EOS and response mask paths use the stock source.

## Build and audit

Wick nvcc 13.1.115 compiled the patch with nvcc -cubin -arch=sm_89 -O3 -x cu -Xptxas=-v. The 4411 exact slot and integer opcode audit ran with the new cubin pin and symbol list, and a separate check validated each same-section direct call target. It decoded all 82,176 16-byte SM89 slots and 148 direct calls. The cubin has no rejected opcode or PTX. The retained cubin has 1,322,848 bytes, down 2,304 bytes from stock.

The eval and AdamW executable sections, constant sections and per-kernel metadata are byte-identical. Training static shared memory remains 46,512 bytes. Stock and patched register counts are 254 and 255. Stack sizes are 272 and 256 bytes. Patched ptxas reports zero spill loads and stores. No timing or hardware occupancy was measured. The fresh replay rebuilt the cubin byte for byte and ran both audits.

From this directory, ./reproduce.sh NEW_WICK_DIRECTORY authenticates the stock inputs, applies omit-kv.patch with zero fuzz, rebuilds and audits, and checks the result against the retained bytes.

## Staged synthetic driver

The driver has a compiled-in seeded configuration matching the real joint geometry, D1024/L6/ReGLU4/PKM8x16, band 1. The four synthetic histories use explicit EOS, stride 24, active lengths 21, 22, 21 and 20, two disjoint four-token spans, and one disjoint same-width decoy. The device path accepts no checkpoint, data tape or supplied mask. It embeds the exact stock, 4410 observer and omission cubins. The isolated observer comes unchanged from authenticated 4410, and the joint AdamW update from authenticated 4411.

The offline build entry is ./driver/build-wick.sh. The host-controls mode exercised all built-in masks and rejected a nonbinary bit, padding bit, terminal EOS bit, wrong flat extent, same-width wrong site and wrong byte types. The host-only mode used no CUDA API. The explicit synthetic-device mode was compiled only. Any future invocation requires separate authorization and Wick's exclusive GPU lock. This stage has no physical launch receipt.

The future run would do one stock four-block backward pass, four isolated stock passes, four isolated 4410 observer passes, and four redirected passes. It compares each full isolated flat, loss/count and carry/shift and reconstructs the measured group stock result. Each sink is compared to its own observer lane's original-time sums. The full redirected gradient must equal the stock flat with exactly those K/V words subtracted. The null selector must reproduce stock with a zero sink. Asked/rival/decoy must have distinct sinks and K/V gradients. Each span must carry nonzero K and V in each seeded lane. Stock joint AdamW runs from identical initial weights, moments, seed and rate on physical and reference gradients, comparing all weights and moments. The check protects every unselected parameter slice.

Physical testing still needs to verify the seeded nonzero premise, carry/shift and loss parity, per-lane sink closure, full gradient conservation and optimizer parity. Near-overflow and exact-cancellation vectors remain separate host controls. Timing and ordinary output are outside this build feasibility stage.
