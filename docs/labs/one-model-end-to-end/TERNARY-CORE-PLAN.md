# The ternary core: what to change, and why

Goal: replace the 86,784-parameter mixer with a ~40M-parameter ternary core, so the parameter
budget goes into the part that computes rather than the readout table.

## Why the size is what it is

At width 384 the model is 3,232,512 parameters, of which 3,145,728 (97.3%) is the readout table
(8192 x 384). The core -- six layers of recurrence and the harmonic mixer -- is 86,784, or ~14,500
per layer against a transformer layer's ~1.18M at the same width. That is the defect: the deep part
has 1/80th of a transformer layer's capacity, which is why operator changes and width both moved
nothing.

A single ternary matrix at width 768 is 768 x 768 = 589,824 latent parameters. Eight of those is
4.7M -- still too small. A 4x-expanding MLP block is two matrices:

    x -> norm -> W1 (3072 x 768) -> act -> W2 (768 x 3072) -> + x

    2 x 2,359,296 = 4,718,592 per block
    8 blocks      = 37,748,736                      <- the ~40M core

So: 8 blocks, each two ternary layers, width 768, expansion 4.

## Where it goes

`geometric_stack_native.rs` already selects a layer's behaviour from `Config::pattern`, a string of
`r` (recurrence) and `a` (attention) letters:

- validation: line ~1088, `self.pattern.chars().all(|kind| kind == 'r' || kind == 'a')`
- dispatch:   line ~1160, `let kind = self.pattern.as_bytes()[layer] as char;`

Add a third letter, `t`, meaning "ternary MLP block":

1. Accept `t` in the validation at ~1088 (and the `StackArch::Transformer` restriction at ~1091
   stays as it is: `t` is a geometric-path layer, not an attention one).
2. At ~1160, `kind == 't'` runs the block below instead of a recurrence step.
3. Allocate the block's parameters where the other stack parameters are created (the same store that
   holds the mixer's `transport` gains), initialised at `INITIAL_STD` like every other tensor, so
   they are tracked for autograd and appear in the checkpoint.
4. Update whatever reports the parameter count so the new tensors are included.

The layer itself:

    let h = norm(x);
    let a = crate::ternary_dense::dense(&w1, &h)?;    // (tokens, 3072)
    let a = activation(a);                            // relu is enough; nothing exotic
    let b = crate::ternary_dense::dense(&w2, &a)?;    // (tokens, 768)
    let x = x + b;

`ternary_dense::dense` takes `(outputs, width) x (batch, width)` and returns `(batch, outputs)`, so
`w1` is stored as (3072, 768) and `w2` as (768, 3072). Its backward is already exact (see the test in
`ternary_dense.rs`).

## Verification, in order

1. **Block unit test**: random input through one block, compare against a reference built from
   elementwise ops only (as `ternary_dense::tests` already does for the layer). No matmul anywhere.
2. **Parameter count**: assert the built model reports ~40M core parameters before training.
3. **One arm at 4,096 steps** on `tokens-8k-reasoning`, same seed and objective as the 4.6768-bit
   run, and compare bits and top-1. The only change is the core.

## Known risks, in order of likelihood

1. **The quantiser threshold is `half the mean |value|`** -- a BNN default, untuned. If the model
   underfits, test this before blaming the architecture.
2. **`grad_x` and `grad_w` are the naive kernels** (one thread per element, serial over the
   reduction axis): 2.18 and 3.29 ms against a 0.134 ms forward. Tiling them is bounded work and
   takes a layer under 2 ms; it does not affect correctness.
3. **Ternary weights at 40M scale may simply be weaker than fp32 at the same size.** That is a real
   possible outcome and the first run is designed to show it rather than hide it: the comparison is
   against the same model with the old core, not against a transformer.

## What this deliberately does not change

The readout stays at 8,192 identities and the objective stays the same, so the first arm isolates
one variable. Lifting the vocabulary to 32k needs the same popcount treatment on the readout and is
a separate step.
