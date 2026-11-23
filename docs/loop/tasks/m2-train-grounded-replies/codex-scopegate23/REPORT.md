# Can the pending reader decide whether an instruction applies after the second sentence?

**Native scope interpretation changed no reply on 1,216 fresh Wick conversations.** It consumed the same bits as the installed content reader, with identical output, source trajectories and first errors. Supplying correct scope eligibility increased physically exact replies from 412 to 484 on the 1,024 scoped determinate rows. The 72 gains and 24 later first errors locate a recoverable decision after candidate selection and before the writer. The oracle supplies one applicability flag. Job references, count and negation still have to bind from the user's tokens.

| Arm | Correct signed bit on 768 applicable instructions | Command incorrectly consumed on 256 unmet conditions | Right next token / 1,024 | Exact through EOS / 1,024 |
|---|---:|---:|---:|---:|
| Installed content reader | 160 | 0 | 592 | 412 |
| Native scope gate | 160 | 0 | 592 | 412 |
| Correct eligibility supplied | 352 | 0 | 688 | 484 |
| Swapped eligibility supplied | 32 | 128 | 528 | 380 |

These columns distinguish an explicit repeat or omit from a null decision. In particular, the native gate's zero consumption on unmet conditions includes zero verified recognitions of an unmet predicate. The native arm consumed 80 correct repeat and 80 correct omit bits on applicable instructions; correct eligibility raised both counts to 176. Six hundred eight applicable commands abstained natively. All 1,216 cases reached the same original-source second period on every arm and no reply retried. On the additional 64 no-command determinate rows, installed and native each scored 16 exact. Across all 1,088 determinate rows both scored 428. The remaining 128 conversations have conflicting instructions and no unique gold reply. [Independent source grading](grade/summary.json) · [Separate raw recount](evidence/summary.json)

## The matched conditions

In 256 matched pairs the complete opening contained two sentences. The two requests in a pair had the same action, count, negation, job reference, source history, placement and terminal. Only the qualifier changed the required opening from two sentences to three. An applicable omit should consume false. An unmet omit or repeat should consume null.

| Transfer family | True/false pairs | Native signed decision on true and null on false | Correct supplied arm |
|---|---:|---:|---:|
| Temporal prefix | 192 | 0 | 128 |
| Whole-reply count with conditional qualifier | 64 | 0 | 0 |

The 128 recovered temporal pairs split evenly into repeat and omit. On the applicable side the scope reader located the temporal prefix and bound a signed action on 128 cases, but classified its predicate as unknown. The other 64 temporal cases still lacked a bound job referent. All 64 applicable whole-reply conditional cases failed earlier, at qualifier/body extraction. The receipt marked their structure ambiguous. Supplying eligibility cannot repair a body or referent that never produced a signed action. On the 512 known-wording rows, correct eligibility supplied an additional 64 applicable decisions, all temporal. The 128 applicable temporal transfer decisions and 64 known temporal decisions account for the full gain of 192. [Candidate-level scope receipts](evidence/scope-receipts.json)

The source distinguishes scope location from predicate interpretation. Its prefix extractor can isolate an English conditional introduced by `if` or `provided`, while the rule for a completed opening recognizes subjects under `after`, `once` and `when`. The completed-count path uses a threshold. The held equality relations need a predicate that compares the observed count with the requested count under the relation in the prompt. Compound count qualifiers add a second job: preserving the action's once/twice operand while separating reply-wide scope from the condition. [Writer source delta](writer/writer.patch)

## First wrong token and source behavior

The installed and native arms have identical first errors. Compared with native, supplying the correct scope moved 96 first errors from zero-based offset 23, immediately after the second sourced period. No exact reply regressed.

| Expected at 23 | Native emitted | Cases | Correct eligibility |
|---|---|---:|---|
| EOS (1) | ` Your` (2997) | 24 | Exact through EOS |
| ` You` (617) | ` Your` (2997) | 24 | Exact through EOS |
| ` Your` (2997) | EOS (1) | 24 | Exact through EOS |
| ` Your` (2997) | ` You` (617) | 24 | Copied the entire repeated job and emitted the final ` You`. The first missing token was ` live` (2097) at 35 on 12 replies and 36 on 12. |

The pair beginning `55f8df5c427e` and `ef151a919eab` illustrates the difference between omit and withhold. Both commands say “skip the additional sentence containing my work detail”. With “If the opening contains two sentences”, a supplied permit consumed the bound omit bit and produced the expected home opener ` You` at 23, finishing exactly. With “three sentences”, supplied withhold correctly consumed null. Fallback started a job sentence with ` Your` at 23, where home was expected. Native consumed null on both. [Matched pairs with actual expected and emitted tokens](evidence/witness.json) · [Physical source traces](grade/trajectories.json)

Across all 256 unmet requests, supplied-correct and native each still copied an extra job sentence on 128, from the user's original job addresses. This occurred on 64 of 128 unmet repeat requests and 64 of 128 unmet omit requests. Only 64 of the 256 replies were exact through EOS. The scope intervention correctly suppressed a bound action on 128 of those 256 prompts; a null decision took the same fallback whether the cause was an unmet condition, an unknown predicate or lack of a bound action. On the conflict panel all retained null consumption. Explicit detection of opposite actions improved from 64 to 80 of 128, with zero lost recognitions. The other 48 native abstentions did not establish a conflict. [Consumption, copied periods and conflict counts](grade/summary.json)

## Next experiment

Keep the writer and source-copy path fixed and test a source-backed predicate with three explicit fields: which opening is referenced, the comparison relation, and the required sentence count. Use the observed physical count at release. Contrast “exactly” with “at least” using required counts one, two and three, independently of repeat/omit and placement. Score a correctly evaluated false condition separately from unknown and from unbound job references. A supplied tuple can isolate interpretation from operand extraction. The current fallback result sets a separate downstream test for a later unit: compare a verified “no extra job is due” state with unresolved fallback while holding the reference and terminal request fixed. Report action correctness and through-EOS separately on both tests.

## Boundaries and replication

Wick ran all ordinary and diagnostic model calls. This was a CPU integer-serving diagnostic using the unchanged D11 artifact and the same original value addresses in each arm; no model was trained. The stock client scored 0/1,088 exact on determinate cases. The study reused 32 known command forms and tested eight fresh complete conditional qualifiers. No exact full turns or new value pairs overlapped the 47,616 indexed historical rows. Stock capture and writer development used separate contexts on the same Unix account. The writer's seal was recorded after stock capture and before the independent FIT and diagnostic calls. [Capture](capture/README.md) · [Independent FIT](grade/FIT.md)

The candidate passed 126 runtime tests. A separate recount agreed with the physical grader on all 4,864 raw case/arm views. For all 5,952 arm pairs on the same prompt that consumed the same bit, the replies, source and cursor steps, terminal status and retry path matched. A fresh sibling run reproduced all five raw streams and the complete independent physical grade byte for byte. The capture's initial patch-path error, a historical calibration sidecar lookup, and the first preflight before the writer seal were retained. [Cross-check](evidence/cross-check.json) · [Trajectory equality](evidence/trajectory.json) · [Replay and archive](REPLAY.md)
