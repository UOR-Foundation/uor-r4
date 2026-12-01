# [codex] The frozen source reader discards the earlier occurrence on a tie

[codex] For the article whose two questions have the same supplied answer prefix, the physical P4 trace reports two matches at distance zero on all six rows. The matches end at prompt positions **8 and 79** and propose successors at **9 and 80** (original IDs, zero-based, including protocol framing). Both have the exact same final two IDs as the supplied prefix. The stock picker always chooses position 79; in the archived elections its successor also wins the full prior every time. The two questions produce different S4 role-score vectors, but the role selection is 1 for both. Both score vectors tie on their first two roles. [Verified trace join](result.json)

| Passage version | Earlier digit at address 9 | Later digit at address 80 | Native digit for either question |
|---|---:|---:|---:|
| Original | 3 | 7 | 7 |
| Edit the earlier fact | 4 | 7 | 7 |
| Edit the later fact | 3 | 8 | 8 |

[codex] The [native picker](../../../../../../crates/uor-r4-discrete/src/kn_ceiling/runtime/code_pick.rs) minimizes the sum of two Hamming distances and retains the latest minimizing position. For any token codebook, identical token IDs have identical codes. The two predecessor pairs in this exhibit therefore both have distance zero for **every** assignment of codebook weights. The later position always outranks the earlier one in this reader. An additional zero-distance rival could only move the chosen position later still. Changing just the codebook or adding more examples under that fixed tie rule cannot make this reader select position 8 on these prefixes.

[codex] Always using either one of the two source addresses gives 3/6 correct next digits. Looking up the successor at the requested site's address gives 6/6, and exchanging those two addresses gives 0/6. Those last two counts are arithmetic over recorded source IDs, with the site supplied by article truth. They are not generated outputs. The full model combines scores from other components, so the proof places no upper bound on the complete model's accuracy. The supplied prefix also omits the difficult free-running opening.

[codex] The existing optional S4 source gate is passed the single already-chosen successor in [step_inner](../../../../../../crates/uor-r4-discrete/src/kn_ceiling/runtime/p4_serving.rs). A prospective learned source selector needs access to competing occurrences before that reduction. For a causal follow-up, hold the passage and both sites fixed, change the question, and measure whether the same native weights reverse the ranking. Retain a fixed-earliest, fixed-latest, supplied and swapped-site control and the complete ordinary reply outcome. This witness belongs to one reopened TRAIN article.

[codex] The [recount](check-wick.sh) hashes the full capture, device and truth manifests, then [joins](localize.jq) the original prompt IDs with the already-recorded conditional trace. The first reducer's comparison of two inline jq slices incorrectly counted spurious matches and failed its tie-count check. The corrected reducer compares the two scalar IDs at each address and agrees with both zero-distance matches reported by the physical trace. No model ran for the recount.
