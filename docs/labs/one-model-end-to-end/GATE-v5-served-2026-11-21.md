# The served LM on a frozen held-out panel: 5/64, below every control (21 Nov 2026)

## The reading

Artifact `L6-ask-s2.uorlut` (`1ff32e58…`), tokenizer `tokenizer-8k.json` (`7d1d0ce2…`),
panel `conversational-v5` (64 rows: 40 `multi_turn_memory`, 24 `unknowable_or_impossible`), greedy
`serve_step`, cap 64. Replies from `uor-chat --stack --script`, graded by
`chat-grade grade-replies` against `conversational-v5-checks.tsv` (D28 deterministic checks).

| reading | model | control |
|---|---|---|
| acceptable rows | **5 / 64** | 0 / 64 (echo last, echo history, derangement) |
| `multi_turn_memory` exact | 5 / 40 | 0 / 40 |
| `unknowable_or_impossible` abstention | **0 / 24** | — |
| constant "I'm not sure. Can you tell me more about what you mean?" | — | **24 / 64** |
| copy first stated / copy last stated (check-only) | — | 20 / 40 each |
| binding swap (check-only) | — | 0 / 40 |

Paired against the abstention constant: model-only 5, control-only 24, McNemar p = 0.00055.
Against the derangement control: 5 vs 0, p = 0.0625, not discriminating.

Every one of the 5 passes is an exact row whose reply echoes the stated value — `Bruno`, `41`,
`Bradford`, `71`, `Hunter` — with no key word in the same reply. The model never abstains, so it
loses all 24 unknowable rows to a single constant.

## What this means

At 0.22 epochs the served LM is **below the controls** on the only panel whose checks a reply can
fail. The 5 passes are the copy behaviour the checks were designed to catch; the abstention constant
is 4.8× the model.

This is a reading about this checkpoint and budget, not about the architecture at a fair budget. It
does establish two things:

- another 8192-step seed cannot clear this gate, because the gap is 5 vs 24, not noise; and
- the next LM run has to be a multi-epoch run with its DEV split saved, not another 0.22-epoch probe.

## Reproduce

```sh
uor-chat --stack L6-ask-s2.uorlut --tokenizer tokenizer-8k.json --protocol 2 \
  --script SCRIPT.json --max-tokens 64          # one row, transcript JSON on stdout
chat-grade grade-replies out=GRADE replies=REPLIES.json \
  checks=data/panels/conversational-v5-checks.tsv
```

64 rows at 4 threads took **6.1 s** total on the laptop, artifact load included.
