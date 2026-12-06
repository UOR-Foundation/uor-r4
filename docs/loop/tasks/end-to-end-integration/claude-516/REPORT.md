# REPORT: end-to-end-integration, claude-516 (workstream E, Cayley-Dickson feasibility): **DOCS ONLY. A QUATERNION PRODUCT IS NOT CHEAPER THAN THE LIFTING IT WOULD REPLACE IN MULTIPLIES; THE POSSIBLE GAIN IS IN SYNCHRONISATIONS AND SHARED-MEMORY TRAFFIC, AND IT COSTS EXACT REVERSIBILITY.**

Written against `butterfly_kernels_v4.cu` as on main at 34e8490e1 (the claude-514 merge). Nothing here is measured; every number is a count read from the code or arithmetic on those counts.

## What did not work, first

The obvious idea fails on the count. Replace the last two lifting stages of a butterfly (4 lanes, 4 pairs, 3 shears each) by one quaternion left-multiplication:

| Per 4 lanes | Lifting, 2 stages | Quaternion product |
|---|---|---|
| 64-bit multiplies | 4 pairs × 3 = 12 | 16 (`quat_mul_q15`, line 236) |
| Free parameters | 12 shear values | 3 (a unit quaternion from a tangent vector, `unit_quat_wide_q15`) or 4 raw |
| Synchronisations | 2 | 1 |
| Shared loads and stores per lane | 2 each | 1 each |
| Exactly invertible in integers | yes | no |

So at equal lanes a quaternion step has 33% more multiplies and a quarter of the parameters. A gain, if any, is not in the multiply count.

## What changed

Only this note and its ORDER. No code, no bars, no statuses.

## Feasibility arithmetic

Where the time and the operations are (per layer, from the code; `d` = dim, stages = log2 d):

- A lifting pass (`block_lifting_forward`, line 463) costs 3 × (d/2) × log2 d = 1.5 d log2 d multiplies and log2 d `__syncthreads`: 6,912 multiplies and 9 syncs at d512; 15,360 and 10 at d1024.
- A layer runs about 6 + 3 × branches such passes (one `attn_b_in`, four `diag_out` for rotor, key, value and query, one `ffn_b_in`, three per ReGLU branch), so roughly 12 passes at 2 branches: about 83k multiplies and 108 syncs at d512.
- The Hamilton gate (lines 2670–2700, three `quat_mul_q15` per quad plus the mix) costs about 56 multiplies per 4 lanes, 14 per lane: about 7k at d512. It is already a quaternion operator and is under a tenth of the lifting passes.
- The ReGLU product `reglu_forward_q15` (line 205) is one multiply per lane.

Candidate places, in order of promise:

1. **Radix-4 mixing stage in place of two radix-2 lifting stages** (the table above). Multiplies rise 12 → 16 per 4 lanes; syncs and shared traffic halve. For d512 a full pass becomes 4 radix-4 stages and one radix-2 stage: 17.5 d = 8,960 multiplies against 6,912 (+30%), but 5 syncs against 9. Whether that wins depends on whether the pass is sync- or multiply-bound; the E15 counters (item 2) decide that, and until they exist this stays a hypothesis. Octonions go further and worsen the count: 64 multiplies per 8 lanes is 2.67 per lane per bit mixed against 1.5 for lifting and 2.0 for a quaternion.
2. **Quaternion product in place of the ReGLU elementwise product**: u·g per lane (1 multiply) becomes a Hamilton product per 4-lane group (16 multiplies, 4 per lane, +3). This adds cross-lane mixing inside the FF at no sync cost and is bilinear like ReGLU, but it removes the `u ≤ 0` gate, which is the FF's only nonlinearity besides the product itself, so the equal-quality test must include a ReLU-on-u variant. It raises FF multiplies; it can only pay by letting a layer drop lifting passes (a quality question, not a count question).
3. **Replacing the Hamilton gate with an octonion state**: octonion multiplication is not associative, so the backward pass's reuse of `quat_mul` identities (lines 3235–3276, which use `a·b` and `conj(a)·b` as adjoints) does not carry over: the adjoint of a left octonion product is correct, but a three-factor chain such as `conj(q)·(keep·u·h + g·k·x)` is parenthesisation-dependent and must be written out per term. Cost 64 multiplies per 8 lanes against 3 × 16 per 4 lanes today, so +33% on the gate's share of a tenth of the layer.

## Risks that could still kill the unit

- **Exact reversibility.** `block_lifting_backward` rebuilds each stage's input from its output (the `x_out` argument), which is why V4 saves no butterfly activations. Integer lifting is exactly reversible; a rounded quaternion rotation is not (each coordinate is a `round_shift_q15` of a sum of four products). Options: save the radix-4 stage inputs (shared memory or global traffic that the current design avoids), or factor the rotation into six lifting Givens (18 multiplies, worse than the 12 it replaces). This is the likeliest killer of idea 1.
- **Charter §3.3.** A structured 4×4 product is not a dense matmul, and the existing gate already uses hand-written products of this size; an owner reading is still wanted before any build, since a radix-4 mixing stage is closer to a small dense block than a 2-lane Givens is.
- **Parameter count.** A unit quaternion carries 3 values for 4 lanes against 12; "equal quality" at equal parameters is not equal capacity. The test below holds layers and dim fixed and lets parameters differ, and reports both.
- **Pair kernel (claude-514).** Any change to the layer body changes register use; the claude-514 kernel runs at 255 registers, 1 block per SM.

## Measurements

None. This note contains no measurement. The counts above are reproducible with `grep -n "quat_mul_q15\|block_lifting_forward\|reglu_forward_q15" butterfly_kernels_v4.cu`.

## Checks run at the head

Counts read from the file at the head named above; no build, no run.

## Compute

None.

## Skills used

None.

## Still open

This is a model change, so no arm is built until the following is pre-registered in its own ORDER.

**The equal-quality test (what could fail).** On dev-tune, same corpus slice, same token budget, same schedule, three seeds each, arms: main; radix-4 mixing in the last two stages of `attn_b_in` and `ffn_b_in` only; radix-4 in all passes; quaternion FF product (with and without the `u ≤ 0` gate). Pass for an arm: held-out loss within one standard error of main's across seeds **and** tok/s at least 1.10× main's at batch 64 on the same card, measured as in claude-514 (3 interleaved pairs). An arm that matches quality but not speed, or speed but not quality, is a negative and is recorded. Before any of that, the E15 counters should say whether lifting passes are sync-bound, since if they are not, idea 1 has nothing to gain.

## Plain summary

A quaternion product costs more multiplies than the two butterfly stages it would replace and cannot be undone exactly, which the memory-free backward needs. The only plausible gain is fewer synchronisations, and nobody has measured that yet. The FF idea is the cheaper experiment but changes the nonlinearity. Nothing is built; the next step is the E15 cycle counters, then a quality arm if they say syncs matter.
