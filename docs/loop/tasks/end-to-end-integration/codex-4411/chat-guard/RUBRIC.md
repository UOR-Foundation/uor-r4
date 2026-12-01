# Human rating instructions

Read the conversation exactly as supplied and evaluate the replies as independent attempts to answer the final user turn. A reply can be useful in several ways. Judge it on what it provides and use the prior assistant turn when it supplies relevant context. Leave wording preferences, source identities and guesses about the model out of the rating.

For each reply, score each axis from 0 to 2.

| Axis | 0 | 1 | 2 |
|---|---|---|---|
| Helpfulness | Missing, irrelevant, or unusable | Understands the request and makes partial progress | Directly addresses the request with sufficient, usable content |
| Grounding | Contradicts a material detail, invents specific unsupported facts, or misses a central history dependency | Mostly respects the conversation with a minor unsupported claim or missed constraint | Preserves user facts and relevant history, distinguishes assumptions, and makes no material unsupported claims visible to the rater |
| Coherence | Fragmented, repetitive, or internally contradictory | Understandable with a rough transition, minor inconsistency or incomplete ending | Readable, logically connected and complete for the request |

Treat creative content as creative. For factual claims outside the supplied conversation, flag material claims you cannot verify and identify the claim in the note. Credit a concise clarifying question when the request genuinely lacks information needed for a useful answer. Record a short reason for any score of zero or material disagreement.

For each tree and each blinded pair, select the better overall reply, a tie, or both unacceptable. Mark an unavailable rating separately. Use at least two independent human raters when available. Freeze both original responses and ratings before revealing the treatment assignment. Report per-axis paired wins, ties and losses, disagreement and any reconciled decision. Trees are the paired unit. Describe the 16 single-turn and 16 genuine-history groups separately. This is a bounded chat guard.

The coordinator randomizes left/right separately for every tree from a seed held in a separate key. Keep identical transcript formatting across arms. Show exact displayable reply text with a fixed placeholder for unavailable or invalid UTF-8. Keep the raw emitted original IDs and bytes in restricted custody. Omit treatment IDs and diagnostics from the ballot.

Report natural EOS before cap, cap reached, invalid BOS, any client error, display empty and invalid UTF-8 independently of human judgment. Count a repeated four-ID content sequence when the same contiguous four IDs occur at three or more distinct starting positions in one reply. Exclude only a terminal EOS from that loop computation and record the first repeat position. Report natural EOS and loop findings together because a reply may stop after repeating. Preparation records no generation or human ratings.
