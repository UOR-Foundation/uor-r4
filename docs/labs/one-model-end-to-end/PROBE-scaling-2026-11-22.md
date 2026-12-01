# The one-day scaling probe: the no-matmul stack is 2.8 bits worse and 31× slower at 6.3 M (22 Nov 2026)

## What was run

A matched comparison, one seed, one size, on the same corpus, split, token budget and metric:

| | geometric stack | transformer control |
|---|---|---|
| parameters | ~6.3 M (table entries) | 7,084,544 |
| layers / width / MLP | 6 / 256 / 384 | 6 / 256 / 384 |
| vocabulary / context | 8,192 / 512 | 8,192 / 512 |
| tokens trained | 100,663,296 (0.23 epochs) | 100,663,296 |
| optimizer | the trainer's | AdamW, cosine, warmup 200 |
| objective | nearest readout (`--objective nearest`) | masked next-token CE |
| hardware | RTX 4090 | RTX 4090 |

The split: the corpus's first 98 % for TRAIN, the next document boundary to 2 % for DEV; the dev
cap is 524,288 tokens. Both evaluate on the trainer's `build_document_windows` windows: **2,473
windows, 368,891 response-masked targets, 192-token document context**.

The geometric run is the plain trunk: `--hamming-read 0 --hamming-ask 0`, no memory, no extra reads,
so this is an architecture comparison, not a comparison against the memory product.

## Result

| measure | geometric | transformer |
|---|---|---|
| dev bits (mean `log2(rank+1)`) | **6.2050** | **3.4038** |
| dev cross-entropy | — | 4.0999 |
| top-1 | 35,720 / 368,891 (9.7 %) | — |
| nearest | 56,288 / 368,891 (15.3 %) | — |
| wall time | 3,509 s | 113.6 s |

- **Quality gap: 2.80 bits** against the transformer, at the same tokens and near the same parameter
  count (the transformer has 12 % more parameters).
- **Speed gap: ~31×** (3,509 s vs 113.6 s; both include their evaluations). The transformer is
  faster *and* better.
- The geometric stack's step-0 bits is 11.5866 and its final 6.2050; the transformer's aligned final
  is 3.4038 on the same targets.

Both models are weak in absolute terms (3.4 bits is a small-model result, not Opus). The comparison
is about which architecture learns more per token and per second at this scale, and the answer is
one-sided.

## Verdict

The pre-registered rule was: a transformer more than 0.5 bits ahead means the no-matmul architecture
is not competitive at this scale. It is **2.80 bits ahead**, and 31× faster. The first gate fails.

This does not prove that a no-matmul design can never work; it proves that this stack, at the size
and implementation measured, is far behind a standard transformer on quality and speed. The
memory-bandwidth argument is now a measurement, not a theory: the transformer's tensor-core matmuls
trained the same tokens in 1.9 minutes; the table/gather stack took 58.5 minutes.

## What this means for the Opus goal

The goal was a model equivalent to Opus 4.6 in language, reasoning and coding on a single 4090.
This probe removes the architecture as a candidate before the scale question is even reached:

- At 6.3 M parameters the architecture is 2.8 bits behind and 31× slower.
- The transformer control at 7 M is itself far from Opus; scaling it is a compute/data program.
- The 4090-to-Opus compute gap is ~10⁹; no kernel or table trick closes it.

The honest paths are now:

1. **Capability with a proven architecture:** an open-weight frontier-class model (or a conventional
   transformer trained at the largest affordable scale) plus the exact memory as the fact layer.
   This is the realistic route to a capable assistant; the language layer is not this stack.
2. **Efficiency research on a narrow target:** keep the no-matmul work for small, memory-bound
   inference where it can win (the memory chat is instant), not for frontier training.
3. **Frontier program:** a funded cluster, trillions of tokens, years. Not a single 4090, and not
   this architecture without a reversal of the probe.

## What survives

The exact-memory product is untouched: nine attributes, typed abstention, 45/64 on the frozen v5
panel, 21–0 against the best constant. It is the fact layer, and it does not need the LM trunk.

## Reproduce

Geometric:

```sh
train-in-space --data-root probe-root --train-split probe-train \
  --train-sha256 7ab160b6… --train-mask-sha256 104418de… \
  --dev probe-dev --dev-tokens 524288 --out probe-fbs-6m-s1 \
  --objective nearest --fast-rivals 1 --train-as-served 1 \
  --hamming-read 0 --hamming-ask 0 --token-margin 0.02 --writer-address centroids \
  --width 256 --vocab-size 8192 --context 512 --steps 8192 --batch 24 \
  --lr 0.001 --lr-end 0 --seed 1 --eval-every 2048 --samples 0
```

Transformer:

```sh
scripts/probe_transformer.py --train-tokens probe-train/tokens.u16 \
  --train-mask probe-train/response_mask.u8 --dev-tokens probe-dev/tokens.u16 \
  --dev-mask probe-dev/response_mask.u8 --out probe-transformer.json \
  --steps 8192 --batch 24
```

Artifacts: `runs/probe-fbs-6m-s1/` and `runs/probe-transformer-6m-s1-aligned.json` on the pool.
