# claude-490 write-path design (CPU-side, no run yet) [claude]

Why this page: A1 passed (24/24) only because the scorer was handed the right positions: the last BPE of the name in the fact and in the question. The served model does not know those positions, and its key is written 3 tokens after the name (`wk` over the trunk state at the value-writer step, `butterfly_kvread.rs`, `KvRead`). A2 trains a read, so first decide what the read is allowed to see. No rule, no lexicon, no gold index.

## What exists (read from the code)
- Key: `KV_KEY_DIM = 64` coordinates of `wk(norm(trunk output at the writer step))`. Query: the same with `wq` at the read step. Score `kv_score` is a 64-term integer dot product, top-8, integer sparsemax, copy votes.
- Codex AR-006 changed the carry before the key-producing token but kept the final query at the assistant end. Result 12/24 and 0/12 reciprocal. So the query-side frame was never carried. A1 shows the query-side frame is where the information is.

## Options
1. **Name register (rule).** Latch the frame at name ends. Rejected: needs a name detector, which is an actor rule.
2. **Fixed lag.** Key = frame 3 tokens before the writer step. Rejected as the design: it fits the one sentence template. Fine as a control.
3. **Frame ring with geometric alignment (recommended).** Store the equal-norm frame u_t = Φ(n_t) (16 unit quaternions, Q15) at every position in the 512-entry ring beside the existing key. Entry i's identity key is the set {u_{w_i − j}, j = 0..J−1}. The question side uses the last W frames before the assistant marker, mean-subtracted as in A1. Score of entry i = max over (question frame t, lag j) of the integer inner product <q_t, u_{w_i − j}>. The max is an integer argmax, no softmax. The name-end alignment is found by the geometry (the identical-name peak), not by position.

## Gate A1b (CPU, zero parameters, same panel and checkpoint as A1)
Run option 3 with J = 6 and W = 12, no position given. Pre-registered, same thresholds as A1 (n = 24):
- PASS: ≥ 20/24 elections and ≥ 10/12 pairs correct in both fact orders.
- KILL: ≤ 16/24, or the best (t, j) is not the name-end alignment in most elections.
- 17–19: unresolved.
- Controls: option 2 (lag 3, last name token) must reproduce about A1; a shuffled-name control must fall to chance.
Report which (t, j) wins in each election. If the winner is not the name end, a pass is not credited to binding.

## A2 only after A1b
If A1b passes, A2 trains one thing: the integer mix over lags and window positions (a handful of i16 weights) with a pair hinge on both fact orders, on Wick GPU after Stage 2 frees the card and only with Casey's agreement. If A1b fails, write the pivot (L-008) and give the finding to Stage 2 as a probe for the fresh trunk.

## Open limits
One sentence template, three articles, six names. The max over many (t, j) pairs raises the chance of a spurious peak; the KILL clause on the winning alignment is there for that.
