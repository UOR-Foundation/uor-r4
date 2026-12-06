# claude-524 report — synthetic read harness, first race [claude]

Toward the working chat model (goal lock, Casey 6 Dec): this unit says which kind of memory can carry a token across 4,096 tokens of context in integers. It trains no model and moves no headline. **M2 blind 21/128, bar 52/128, not moved.** $0, 32 seconds on four CPU cores, head of this PR, `harness/` (one Rust file, no dependencies), evidence `evidence/run1.jsonl`.

## Negatives first
1. **R3, the fixed recurrent state read through trained state rows, scores 0% on every task at every length, 64 included** (best cell 0.07%). This is the form the trunk has had: a bounded state in, a trained table out. It cannot return a token it was told earlier in the same sequence, at any length, because nothing in it stores a per-sequence binding. No amount of corpus training changes that.
2. **R2 at 2^12 cells fails at 4,096** (COPY 9%, RECALL 37%, ALIAS 29%, INDUCT 63%) and misses COPY at 512 (92%). A superposition memory has a capacity, and 4,096 cells of 12 counters do not hold 4,096 tokens of context.
3. **A pass here was expected for R1 and is not news** (recorded in the ORDER). The tasks have exact single-token keys. claude-512 already measured that exact repeats cover 34% of told facts in conversational data. Nothing in this run shows a read that works when the question names the fact in other words it has never seen.
4. Held-out aliases: 0% for every candidate, as stated beforehand. A link never seen in training is not recoverable from a single token.
5. Not done: the integer attention with learned query and key (Path A) was not ported; the softmax transformer reference was not run (no toolchain here). No fresh-context red team of the ORDER was run before this first race; the bars were recorded and pushed before the code ran, and a red team is ordered before stage 2.

## Result (percent correct, three seeds; bar 95% on every cell)
| task | length | R1 session rows | R2 sign-keyed, 2^16 cells | R2 sign-keyed, 2^12 cells | R3 recurrent state rows |
|---|---|---|---|---|---|
| COPY | 64 | 100 / 100 / 100 | 100 / 100 / 100 | 100 / 100 / 100 | 0.03 / 0.03 / 0.00 |
| COPY | 512 | 100 / 100 / 100 | 100 / 100 / 100 | 92.2 / 92.5 / 92.1 | 0.01 / 0.01 / 0.02 |
| COPY | 4,096 | 100 / 100 / 100 | 95.6 / 95.7 / 95.7 | 9.2 / 9.5 / 9.2 | 0.02 / 0.01 / 0.02 |
| INDUCT | 64 | 100 / 100 / 100 | 100 / 100 / 100 | 99.9 / 99.9 / 100 | 0.00 / 0.04 / 0.00 |
| INDUCT | 512 | 100 / 100 / 100 | 100 / 100 / 100 | 97.9 / 98.2 / 98.1 | 0.00 / 0.02 / 0.04 |
| INDUCT | 4,096 | 100 / 100 / 100 | 99.3 / 99.4 / 99.4 | 62.9 / 63.0 / 62.6 | 0.00 / 0.01 / 0.00 |
| RECALL | 64 | 100 / 100 / 100 | 100 / 100 / 100 | 100 / 100 / 100 | 0.07 / 0.00 / 0.00 |
| RECALL | 512 | 100 / 100 / 100 | 100 / 100 / 100 | 96.5 / 96.2 / 96.5 | 0.00 / 0.02 / 0.02 |
| RECALL | 4,096 | 100 / 100 / 100 | 99.0 / 98.8 / 99.1 | 37.4 / 37.1 / 37.9 | 0.01 / 0.05 / 0.00 |
| ALIAS (seen) | 64 | 100 / 100 / 100 | 100 / 100 / 100 | 100 / 100 / 100 | 0.00 / 0.00 / 0.00 |
| ALIAS (seen) | 512 | 100 / 100 / 100 | 100 / 100 / 100 | 97.5 / 97.1 / 96.9 | 0.03 / 0.03 / 0.00 |
| ALIAS (seen) | 4,096 | 100 / 100 / 100 | 99.3 / 99.1 / 99.5 | 28.9 / 29.0 / 28.2 | 0.00 / 0.00 / 0.00 |

Largest number of memory reads on one scored token: R1 11, R2 41, R3 1 (bound 64). Scored targets per cell: 1,792 to 16,360 per seed.

## Against the bars
- **R1 session rows (hierarchical computed address): PASS**, every cell 100%.
- **R2 sign-keyed superposition at 2^16 cells: PASS**, lowest cell 95.6% (COPY at 4,096, close to the bar). At 2^12 cells: **FAIL**.
- **R3 recurrent state rows: FAIL.**

## What it means for the working model
- The memory that carries context has to store **per-sequence bindings at computed addresses** and has to **grow with the context** (or be sized for it). R1 does that exactly; R2 does it approximately and needs about sixteen cells of twelve counters per token of context.
- A bounded recurrent state, however it is trained, is not that memory. That is the design the corpus runs kept training.
- The one trained part that worked is small and local: a **canonical-key row learned by counting with a computed label** turned an alias into its key on 100% of seen aliases, with one extra read. That is the piece that has to scale to language.

## What a pass earns, and the next unit
The ORDER said a pass earns one corpus-free step toward language, not a training run. That step is stage 2 of this harness, also minutes on a CPU: the same four tasks with language-shaped keys, where every real run failed.
- keys of two to four tokens with filler words between them;
- queries in wordings never paired with their key in training, so the link has to come from a learned word-to-word association;
- answers of several tokens, copied with a cursor;
- queries with no stored answer, which must be answered "not told".
Candidates: R1 and R2 with the canonical-key row extended to word pairs, and the integer attention with learned query and key as the incumbent. Bars are recorded and red-teamed before it runs. The design that passes stage 2 is the read of the working chat model, and training that model is the unit after it.
