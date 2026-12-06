# Red team: bet E1 (ternary XOR/popcount read kernel)

**1. Speedup.** 3x on CPU is unsupported. Key reads are mostly memory-bound. Against int8, 2-bit packing cuts bytes 4x, so a gain needs a bandwidth-limited read and a baseline that is not already SIMD (VNNI/sdot). Against a scalar or autovectorised loop, 3x is easy and meaningless. Against tuned int8 SIMD it is doubtful, because popcount needs VPOPCNT or Harley-Seal to beat 64 MACs per instruction. On the 4090, __popc runs at 1/4 the INT32 rate and the read is bandwidth-bound, so 2x holds only if keys are cache-resident.

**2. Model change.** The card says ternary keys are a model change, then gates on "same ternary values", so the test is a layout swap. No accuracy gate exists. Query side is unspecified: if queries stay int8, there is no pure XOR/popcount form and bit-plane expansion is the real cost.

**3. Baseline.** "Current int path" is not named by file, SIMD level, layout or build flags. Add a tuned int8 SIMD dot and the same ternary values stored as int8 as controls. Without them PASS cannot be told from a weak reference.

**4. Calibration.** PASS is judged on the kernel, but Amdahl bites: 3x on a 20% read is 1.15x end to end. KILL at 1.5x kernel-only is lenient. Make end-to-end tokens/s the PASS metric. 10^4 real vectors is thin but acceptable for exact integer equality.

**5. Lock.** Popcount(XOR) over ternary words is an exact bounded integer dot product, admitted by D94. It is not a GEMM only if called one read at a time. State that, and ban the CUDA bmma popcount (a tensor-core MMA) explicitly.

**6. Hidden help.** There is no leakage, since nothing is learned. The risk is the benchmark: ternary keys packed outside the timed region hide quantisation and packing cost. Time pack/unpack too, and any bit-plane expansion of queries.

**Single change that makes it start-ready:** add a pre-registered clause naming the fair baseline (int8 SIMD reference plus packed-int8 control), declaring keys and queries already ternary in the shipped model (or splitting a separate model bet), and making PASS the end-to-end tokens/s against that baseline.

**Verdict: START WITH CHANGES.**
