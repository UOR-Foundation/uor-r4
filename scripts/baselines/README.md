# Matched transformer comparator

The baseline the geometric stack is judged against. It exists because every number this project has
produced is relative to its own control; this is the only thing that says whether 6.27 bits is behind,
level or ahead.

## Why it lives here rather than in the crates

The vendored Candle has `exp`, `softmax`, `log_softmax`, `sigmoid` and `silu` **deliberately disabled**
(D29). A transformer needs them. Re-enabling them in `third_party/candle-nn` would breach the boundary
the geometric model is built on, so the baseline carries its own stack — its own Python 3.12 environment,
its own softmax — and reads the same token files. Nothing in this directory is on the geometric path.

Setup (no torch in the system Python, which is 3.14):

    uv venv /tmp/opencode/tfenv --python 3.12
    uv pip install --python /tmp/opencode/tfenv/bin/python torch numpy

## What is matched, and what is not

| item | matched? | how |
|---|---|---|
| corpus tokens | yes | the same `tokens.u16` / `response_mask.u8` |
| windows | yes | the same BOS-delimited 512-token rule; the dev panel reproduces 144 windows / 50,403 rows exactly |
| vocabulary | yes | 8,192 |
| budget | yes | 12,288 steps x batch 6 x 512 tokens = 37.7 M |
| panel | yes | `/tmp/opencode/dev`, 50,403 scored rows |
| metric | yes | rank-code bits, `mean log2(rank + 2)`, computed the same way on both sides |
| parameters | yes (core) | w=64 l=1: 98,688 core against the geometric model's 86,400; totals 3,244,416 vs 3,232,512 |
| positions | no | RoPE (no parameters) against the geometric model's implicit order |
| optimiser | no | AdamW (betas 0.9/0.95, wd 0.01, cosine to 10%) against the geometric stack's AdamW |
| training objective | **no** | full-vocabulary cross-entropy against a margin hinge over fast rivals |
| training data | no (2 %) | 883,449 windows here against 862,924 in the Rust loader, which drops unused documents |

The two `no`s in bold are the ones that matter when reading a gap: the transformer is trained with the
stronger objective, and its learning rate is swept while the geometric model's has always been
`--lr 1e-3 --lr-end 0`.

## Reading a result

Both sides report the **rank code**, not a likelihood: the geometric stack has no likelihood to report,
and its rank code is an optimistic bound. Comparing its rank code to a transformer's true cross-entropy
would flatter the geometric side, so the transformer's cross-entropy is never used in a comparison — only
its rank code.

Dense top-1 must be compared, not the geometric model's served top-1 (the 512-candidate writer finds
fewer answers than the dense scan by construction).

## Known-invalid results

A w384/l4 run (7.4 M core) scored 5.90 at `lr 3e-3`, worse than the 0.49 M model. That is an LR
artefact — 3e-3 is too high for that size — and it is not a capacity result. Per-size LR tuning is
mandatory before any scaling claim.

## Commands

    # once
    python tf_baseline.py build

    # a size, with its own LR sweep before the full run
    for lr in 1e-3 3e-3 1e-2; do
      python tf_baseline.py train --width 64 --layers 1 --steps 2048 --lr $lr
      python tf_baseline.py eval --model tf/runs/w64l1_lr${lr}_s1.pt
    done
    python tf_baseline.py train --width 64 --layers 1 --steps 12288 --lr 3e-3
    python tf_baseline.py eval --model tf/runs/w64l1_lr0.003_s1.pt
