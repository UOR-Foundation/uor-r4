# claude-500 order — Q0: score the trained V4 line through the D87 mass instrument on DEV-tune [claude]

Bet card: `docs/program/bets/bet-q-quality-gate.md`. Written before any code or run. Wick CPU only; DEV-test sealed; no GPU, no rented pod in Q0.

## Units
- **U0 pin (PROTOCOL.md, committed first):** name the V4 model(s) scored: the Butterfly V4 `c0` chat model (claude-454) and, if it exists on Wick, the best saved V4 trained on the D87 corpus; for each: sha256, parameter count, dim, layers, vocabulary (the 4,096 head), and the tokenizer. The tokenizer of the reference (D87 tokenizer) must be the one the model uses; if not, record it as a blocker and stop (bits per byte would not be comparable).
- **U1 normaliser (fixed here):** for each target position the model's coarse and fine head scores are turned into masses by the exact integer sparsemax already in `crates/uor-r4-native-vector` (`kv_sparsemax` form) applied per stage over the admissible cells, with the coarse mass times the fine mass in Q48 and every token floored at one Q48 unit, the same floor rule as R*. No softmax, no exp, no float. Any alternative normaliser is a new ORDER.
- **U2 instrument gate:** (a) the masses file for a 2,000-target slice is bit-identical across two runs and across CPU thread counts; (b) the argmax of the masses equals the served argmax (`step_greedy`) on every probe of the slice; (c) the P0 scorer reproduces R*'s published DEV-tune number (1,432,318 micro-BPB) from the reference masses; (d) every target mass is finite and at least one unit. Any failure: no result.
- **U3 score:** all DEV-tune targets, for each pinned model, an untrained V4 of the same shape, and unigram and T2 count tables through the same masses-to-bits path. Report micro-BPB all and novel with the P0 scorer's 95% interval.

## Decision rule (recorded now)
- `<= 0.8 x R*(DEV-tune)`, all and novel: open a single-shot DEV-test pre-registration with a non-author FIT (not part of this order).
- `>= 1.0 x R*(DEV-tune)`: record that the trained geometric line is behind the count reference at this size. Not a mechanism closure.
- in between: record the ratio; Q1 (table-size scaling) is pre-registered next with its threshold set from the seed noise.
- If the untrained control scores better than the trained model, or the model is worse than unigram, report it first and stop the stage as an instrument or training failure.

## Reported either way, negatives first
Instrument gates; micro-BPB all and novel per model and per control with intervals; fraction of masses at the floor; mass concentration (top-1 mass share) so a collapsed sparsemax is visible; sizes and hashes of the masses files (outside git); where the model is worst by token class if cheap.

## Constraints
No softmax, matmul or dense MLP in anything committed. No change under `crates/` except a new bin or example in the unit's own folder. DEV-test untouched. No API keys read or printed. No committed binaries or masses files. One push per finished unit.
