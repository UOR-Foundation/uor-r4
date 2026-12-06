# AR-027s: original native TRAIN lexical actor/value permutation feasibility and bounded gradient pilot

**Scientific disposition: native feasibility PASS, native small-budget original BPE pilot PASS, semantic actor-source binding still FAIL. NO model promotion or architecture change.** The original UORBFY04 model checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and original ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 remained frozen. All source actor names and value tokens were drawn ONLY from the original TRAIN article pairs 0,2,3. Strict articles 1,4,5 and the sealed S21 TEST were not used for new gradients or training.

## Full native lexical-feasibility roster

A native optimized-release Wick run validated all **288** TRAIN-only lexical prompts: 3 actor-name pairs × 3 value-token pairs × 2 actor-name swaps × 2 value-pair reversals × 2 fact presentation orders × 2 value assignments × 2 actor questions. Its independent saved-only auditor confirmed 288 unique cells and 291 original native records, all nine actor-pair/value-pair crossing cells of 32 prompts each, original dialogue role protocol, all six unique BPE value targets and exact immutable causal writer-key step=source-value step-1. Every original target is exactly one leading-space ByteBPE token and occurs uniquely in the prompt's facts, with no duplicate actor source tokens. Native prompt input lengths are 32 to 35 tokens, so physical writer offsets are read from actual encoded positions, not assumed constant across lexical substitutions.

The frozen ordered roster signature is SHA256 c9e1909b1865877c0c3c535334fefa2e6f0343861e8ef5d71247fb77725155cc. The independent JSONL SHA256 is 4b32d4ec890599c5f7fd87a46a275fa19645f31372f519a6592dd4eb36a58b67. A first native run correctly generated all 288 records but aborted on a research-only serialization guard: the optional Cayley transport sidecar cannot be serialized back to original unversioned UORBFY04 bytes. This was an invalid end-check in the experimental harness, not a model failure. I replaced that check with the untouched original model checkpoint identity, rebuilt, reran successfully, archived the failed attempt separately, and excluded it from the PASS native result.

## Bounded original masked next-BPE pilot

Rather than immediately launch 576 expensive original BPTT cases, a preregistered small-budget native Rust pilot crossed all 3 actor-name pairs × all 3 value-token pairs × both fact orders × two actor questions, coupling assignment swap to fact-order reversal to obtain **36** real distinct frozen TRAIN prefixes, with correct and deliberately wrong other-actor original BPE target on EACH prefix = **72** actual original native next-BPE BPTT calls. This is a *subset*, not the full 288-prompt 4-level lexical experiment: it does not cover all independent actor-name and value-pair flip factors, and no statistical generalization claims follow.

| Actual ring1 original TRAIN native pilot | Correct next BPE supervision | Wrong next BPE control |
| --- | ---: | ---: |
| Unique native causal prompts | 36 | 36 (same inputs) |
| Original masked next-BPE total loss | 73,552,624 | 74,506,540 |
| Positive sparsemax singleton support | **31/36** | **31/36** |
| Cases with two or more competing positive sources | **5/36** | **5/36** |
| Nonzero centered Q/K score-gradient cases | **5/36** | **5/36** |
| Actor source Q/K score direction favors queried actor | **17/36** | **17/36** |

The pilot confirms the original training-only lexical actor/value permutation does not automatically create actor-conditioned geometric source ranking, even when actor names and value pairs are crossed across three TRAIN articles. Target choice changes the original language loss but cannot change original native forward physical selection on the same prefix. The same geometrical singleton-credit bottleneck remains in 31/36 inputs. Correct actor source Q/K ranking is below chance at 17/36, but this tiny selected pilot is not sufficient for population inference.

## Exact experimental scope and controls

Original native checkpoint/tokenizer/compiled source and binary SHA256 recorded; original fixed ring1 Cayley research transport, original integer Q/K scoring, original top-k/sparsemax and original masked native next-BPE gradient computation. No actor identity or source writer index used as gradient supervision, no inference alteration, no transformer or dense runtime matmul introduced. Posthoc original Q/K source scores and source addresses were recorded for grading, never used by model updates. No checkpoint saved or promoted; original model unchanged, no heldout gradient data accessed, no S21 TEST, no rented GPU.

Independent saved-only auditors audit_roster.py and audit_pilot.py check the complete 288-input feasibility inventory, frozen input and role-protocol seals, causal writer steps, original TRAIN lexical-pool constraints, actual 72-target native pilot and paired correct/wrong prefix/QK/positive support invariance. These are evidence audits and do **not** reproduce original native forward or BPTT. Both audits reexecuted byte-identically. Native raw 291-row feasibility and 75-row pilot JSONL/stderr/checksum receipts validated by SHA256 and byte-mirrored to Plexpool. The failed first attempt is preserved separately with aborted SHA256.

## Research decision and next falsifier

This stage demonstrates that real cross-lexical actor/value prompts are feasible in the original native model, and that source-credit collapse survives a first small balanced TRAIN-only permutation pilot. It does **not** yet distinguish lexical value-token geometry from semantic actor identity on the larger full factorial. Next economical step: extend to the remaining independent actor/lexical permutations with a stronger source-independent causal gradient attribution and matched wrong-target control. Only change a geometric inference or learning operator after the lexical matrix reveals a stable testable mechanism. A heldout source-selection and original generated next-BPE acceptance test is still mandatory before semantic promotion; increasing sparsemax support or training epochs alone remains unproven.

**Raw paths:** Wick /mnt/nvme2tb/r4-research/run-logs/ar027s-native-lexical-roster-fixed.jsonl and ar027s-original-native-BPE-lexical-pilot.jsonl, with identical copies, stderr and checksums in mirrored /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch. Compact native auditor receipts are in evidence/. This research is original native computation, not simulation or hypothetical implementation.
