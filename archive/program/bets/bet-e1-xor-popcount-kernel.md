# Bet card E1: ternary XOR/popcount similarity kernel (efficiency workstream)

Drafted 5 Dec 2026 by the PM from Casey's direction (D95 proposed). Red team verdict: START WITH CHANGES (bet-e1-redteam.md); changes applied below. **Lead:** an efficiency session (the coordinator spawns it). **Measurement owner:** antigravity (cover deepseek). **Gate date:** CPU result Tue 8 Dec; GPU result Fri 11 Dec on a free Wick card.

**Headline served:** workstream E, tokens/s for eval and serve on Wick CPU, Wick 4090 and M1. Today's number: the lead measures it first (baseline run, same checkpoint, same inputs) and records it before any change; no baseline, no run.

## Hypothesis
The integer dot product used in routing and in-context KV reads (D94) can be computed on ternary-packed vectors (2 bits per element, values -1/0/+1) with two XORs/ANDs and popcounts per 64 elements, giving at least 3x the tokens/s of the current int path for that read on CPU and at least 2x on the 4090, with outputs identical to the integer reference when the same ternary values are used.

## Why not a variant
No prior efficiency unit exists in this program. The first ORDER must say whether this changes the model (quantising keys to ternary) or only the kernel (keys already ternary). Only the second is an optimisation; the first is a model change and must be read against M2 numbers as a separate bet.

## Design constraints
Direction lock: no matmul/GEMM, no tensor-core/MMA, no softmax. Popcount of XOR on packed words is bitwise, not a matmul. Bit-identical replay across CPU/GPU/M1 (D85). No committed binaries. Wick shared: nvidia-smi first, one GPU job at a time, Shannon jobs have priority.

## Fair-baseline clause (pre-registered, from the red team)
- Baseline is named in the ORDER by file, SIMD level and layout: a tuned int8 SIMD reference (VNNI/sdot where the CPU has it) plus a packed-int8 control. Beating a naive loop does not count.
- Keys and queries must already be ternary in the shipped model; otherwise quantising them is a model change and a separate bet with an accuracy gate against the M2 panels.
- Timed region includes packing, quantisation and bit-plane cost. PASS is end-to-end tokens/s against that baseline, with the kernel number reported beside it.
- Under the lock, popcount(XOR) is one exact bounded integer dot product per read (D94). CUDA bmma/popcount tensor-core paths are banned (MMA).
- State the read's share of step time first; if under 20%, the expected end-to-end gain is bounded (3x on 20% is about 1.15x) and PASS is set on that bound, not on 3x.

## Gates
- **Step 0, CPU:** same-session microbenchmark on real Stage 2 key shapes. PASS: >= 1.5x kernel over the tuned int8 SIMD baseline (3x is the stretch target) with 0 output differences on >= 10^6 random and 10^4 real vectors. KILL: < 1.0x or any difference.
- **Step 1, GPU, after PASS:** CUDA popcount kernel, no MMA. PASS >= 1.5x end to end on the read, 0 differences. KILL < 1.1x.

## Controls
Reference run on the same machine in the same session (no cross-day comparison), 3 repeats, median and spread, thermal and other-process state logged (c7_gpu_e8_master has slowed Wick by 10-23%).

## Next cards (not started)
E2: Z/256Z residue encodings with XOR. E3: Cayley-Dickson (quaternion/octonion) products for the Hamilton-gate feed-forward, measured against the current gate. Each needs its own card and red team.

## Budget
CPU only for step 0 (4 working days); Wick GPU for step 1; no pod unless Wick cannot run the shape (then inform Casey).
