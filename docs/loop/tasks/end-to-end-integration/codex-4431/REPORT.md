# [codex] Actor information survives the native transition but the ordinary read does not bind it

## What did not work, first

The original checkpoint chose each actor's correct value on **0/28 reciprocal comparisons**. Injecting the matching early actor contrast into both late normalized states, then using the unchanged native WQ and WK, produced **1/28**. Reversing the contrast at both boundaries produced **2/28**. No intervention solved all four assignment/order conditions of any article. On the five name pairs with equal BPE length as well as identical final subtokens, every one of the nine intervention configurations scored **0/20 reciprocal**. The matching patch is not a demonstrated repair.

## What changed

We used the 56 public single-message prompts and archived vectors from [NCQ-001S.25](https://github.com/UOR-Foundation/uor-r4/pull/4413). The new measurements transplant recurrent state, decode actor distinctions within a boundary across changed facts, and intervene on the difference between actors immediately before the real geometric projections. They use the original 1,024-dimensional native state, 64-dimensional read, and actual visible memory. The separate [learned-key study](https://github.com/UOR-Foundation/uor-r4/pull/4411) uses another reader and different prompts. No learned key or external actor code participates in the present intervention.

## Measurements

### What survives the recurrent transition

On each passage, ask both actor questions. At question actor-end, replace only recurrent carry and shift history with the states from the opposite question on that same passage. Preserve recipient KV memory and replay the identical suffix to the ordinary answer boundary. The 64-dimensional final WQ changed on **56/56 directed swaps**. Substituting both recurrent fields reproduced the donor's exact late normalized state and projected WQ on **56/56**. Carry alone and shift history alone each changed the final state but neither reproduced the complete donor on any of the 56. Forty swaps also matched the absolute early timestep.

At source actor-end, use a donor with exchanged actor identity but the same physical source ordinal and value there. Replaying the recipient's suffix with both recurrent fields reproduced the donor's exact pre-value normalized state and 64-dimensional WK on **56/56 distinct actor-write comparisons**. They appear twice in the raw data because each resulting key was also scored under both questions. Forty-eight of the 56 matched absolute timestep. At the first statement, the differing prefix up to the writer contains only the change of name. Exchanging a future value under the same actor changed none of the 28 measured first-writer states, covering 14 distinct article/order contexts. This reproduces the causal timing control without using the future value in the writer.

Identity transplants preserved the entire measured cache, KV memory, carry, shift history and emitted decision. Unrelated-actor transplants at the same ordinal, absolute timestep and with the identical remaining suffix also reproduced the donor's late normalized state in every available full-state transfer (50/50 distinct writes and 48/48 queries). Exact donor reproduction identifies a sufficient path for changes to survive a deterministic suffix. The unrelated controls show why reproduction alone cannot establish actor-specific binding. The separate matched-reference and native retrieval measurements address that question. [Causal observations and controls](evidence/transport.jsonl)

### Can the late representation distinguish the actors?

For each actor in each passage, compare its state to labeled reference states for both people in crossed contexts. At the writer, both references occupy the same physical ordinal as one another, opposite the recipient's ordinal, with the alternate value at that slot. At the query, the reference passage reverses both statement order and assignment. We count a condition only if **both** actor states are strictly nearer their own reference by coordinate-wise L1 distance. The two candidate identities are supplied to the diagnostic. It measures within-pair recoverability across contexts and does not implement inference.

| Stage | Native normalized state, 1,024 coordinates | Native normalized state, first 64 | Actual WK or WQ, first 64 | Actual WK/WQ on equal-length pairs |
|---|---:|---:|---:|---:|
| Source actor-end | 24/28 | 28/28 | 27/28 | 19/20 |
| Pre-value writer | 28/28 | 28/28 | 25/28 | 19/20 |
| Question actor-end | 28/28 | 28/28 | 28/28 | 20/20 |
| Final answer boundary | 28/28 | 28/28 | 28/28 | 20/20 |

At the late boundaries, both the stored key and the final query passed their own native-coordinate identity probes in **the same 25/28 contexts**. The ordinary query-to-key read succeeded reciprocally in none of them. This distinguishes information preserved in a view from compatibility between two views. These are seven exposed pairs, each tested under dependent permutations. The evidence is compatible with lexical-sequence information, without establishing a general semantic identity variable. [Verified measurements](evidence/verified.json)

### Why does the ordinary score fail?

In 27/28 contexts the two questions preferred the **same** source. In the remaining context they both preferred the wrong source. Let mA and mB denote each question's signed correct-minus-partner margin. Then twice the query-sensitive alignment is mA + mB; twice the shared preference for A over B is mA − mB. Both questions can succeed only when the alignment is larger than the absolute shared preference.

The native reader had positive alignment in **20/28** contexts. A retrospective independent integer source offset could in principle make both margins positive on those 20. In the other eight, no question-independent offset could. The median doubled alignment was **2,817** native score units and the median absolute doubled shared preference was **67,533**. These are separate medians across contexts. This localizes a large source preference on this panel while showing that addressing bias alone cannot repair every case. [Context-by-context integer margins](evidence/score-bias.json)

### What happens when only the actor contrast is transported?

Holding the late pair midpoint fixed, substitute either its own late difference (no-op), the corresponding early actor difference (+), or its negative (−). Reapply the actual WK and WQ. Only the two labeled original value keys can change on the writer intervention. Everything else in visible memory competes normally. The table reports strict reciprocal preference of the labeled values out of 28 contexts.

| Writer intervention | Native query | Matching early query contrast | Reversed early query contrast |
|---|---:|---:|---:|
| Native writer | 0 | 0 | 0 |
| Matching early writer contrast | 1 | 1 | 1 |
| Reversed early writer contrast | 0 | 0 | 2 |

With the matching intervention at both boundaries, 28/56 individual target margins were positive, versus 27/56 native. The original target ranked first in the whole memory on 1/56 patched questions and had positive sparse mass on 8/56, versus 0/56 and 4/56 native. The one full-memory first place was a strict score win. The integer midpoint construction incurred at most a one-unit difference residual; the synthetic state can leave the native range observed for that pair. The analyst supplied matching addresses, alternate states and a second question. The experiment neither trains a transform nor provides one to a client. [Implementation](transport/src/experiment.rs) · [Registered conditions](CONTROLS.md)

## Checks run at the head

The Mac replay matched all 56 archived baselines, including the published normalized, WQ and WK vector slices, source scores, ranks, sparse masses, and native top-k decisions. The projection no-op matched the actual final query, both actual stored keys and the complete native top-k/sparse read. The runner retained 3,209 rows in 7.28 seconds on the Apple M1. The independent verifier reconstructed all 448 recoverability readings whose vector slices are present in the S25 archive. It also checked coverage, donor selection, score arithmetic, no-op equality, and bounds on integer residuals. It rejected seven corrupted evidence streams. Original checkpoint and tokenizer passed their SHA-256 checks. [Reproduce the result](REPLAY.md)

## Skills used

[codex] used the project's native state contract to keep model and optimizer bytes immutable, patch only named research-copy fields, and verify unpatched and no-op paths against the original integer model.

## Still open

The data rule out complete erasure of the tested actor distinctions at either late boundary. They do not identify a unique transformation between the two representations. A learned, language-only read would have to make the actor-sensitive component usable across query and key while controlling their shared source preference. The native results here supply a comparison for the independent mathematical transport track. The appropriate decision is to preserve the ordinary reader and keep these labeled interventions diagnostic.

## Plain summary

After the question ended, the model still distinguished which person was named. Immediately before writing the value, it usually still distinguished the people there too. Its normal score nonetheless sent both questions to the same fact in 27 of 28 cases. Preserving the early actor difference by itself did not make the two late representations work together.
