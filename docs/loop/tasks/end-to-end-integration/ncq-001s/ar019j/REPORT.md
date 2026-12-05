# AR-019j: fixed-token association fails compositional binding

**Disposition:** COMPLETE preregistered original-native experiment on Wick, executed once; independent saved-only audit PASS. Canonical actor binding control 32/32 PASS, but all five harder panels FAIL 0/32 each; strong out-of-template generalization FAIL. No R4 model or inference logic promoted.

## Frozen scientific provenance

- Protocol committed before source implementation as d62c4402f; standalone Rust executable and dependency manifest committed before original frozen model inference as b63f62c27.
- Original frozen UORBFY04 SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; original tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a1bcabf973d4d0cc2c4c1f38e1e? NO: the actual tokenizer hash is a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Both verified in the pinned runtime and independent auditor. S21 TEST unopened. No model training, checkpoint promotion, transformer, softmax or native production change.
- Locked prior AR019h learned scalar operator: query suffix q=8 tokens, ngram width 3 BPEs, source token offset d=2, earliest identical prior ngram, fallback original native greedy if no match. No new tuning or source oracle. Inference receives only raw BPE token sequence and fixed integer parameters. It is a generic exact-token symbolic positive control, not a learned geometric language model.
- Original native reference versus optimized prepared greedy, coarse/fine hidden, causal KV memory and carry are asserted equal at every step. Physical KV source key previous-writer lag checked at every step. 192 independently reset native prefixes and 8,208 original BPE input steps; native release executable exited zero.
- Immutable native JSONL receipt SHA256 dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a, containing seal1, eligibility4, native rows192, summary1 = 198 lines. All four registered actor/value tuples accepted without substitution.
- Independent saved-only auditor reconstructs every registered text from the factorial grammar, BPE target ID from frozen vocabulary, full native prefix using independent byte-level BPE decoding, all input hashes, raw-token matching, source indices, copied tokens, abstentions, and full reciprocal counts. Cross-checks 32 canonical rows against immutable AR019i original native evidence. Auditor does NOT reimplement native butterfly forward/backprop or establish statistical general language performance.

## Frozen results

Each panel includes four previously registered AR019i actor/value tuples, two orders, two swaps, and two queries: 32 prompts /16 reciprocal actor episodes.

| Panel | Correct | Correct second /16 | Reciprocal /16 | Abstain | Frozen original greedy |
| --- | ---: | ---: | ---: | ---: | ---: |
| Canonical control | 32/32 | 16 | 16 | 0 | 0/32 |
| Intervening variable-length clause | 0/32 | 0 | 0 | 0 | 0/32 |
| Passive relation | 0/32 | 0 | 0 | 0 | 0/32 |
| Pronoun reference | 0/32 | 0 | 0 | 32 | 0/32 |
| Actor-to-container-to-object two-hop | 0/32 | 0 | 0 | 0 | 0/32 |
| Repeated actor with wrong predicate | 0/32 | 0 | 0 | 0 | 0/32 |

**Mechanistic attribution:** 128 incorrect nonabstaining matches in four hard panels, plus 32 pronoun-reference abstentions. Variable clauses select fixed intervening tokens such as a, cross, had, return. Passive wording often selects did or the opposite value. The two-hop panel selects container tokens box (16) or bag (16) rather than contents. Repeated-actor distractors select the token the all 32 times. These are actual frozen BPE outputs from the native receipt.

## Scientific decision

The canonical 32/32 result reproduces AR019i. Every challenging panel violates its preregistered threshold of at least 12/16 complete reciprocal episodes and at least 8/16 second-presented correct answers. Aggregate 32/192 must NOT be described as compositional transfer. Historical actor names were already evaluated in AR019i, and pronoun reference has author-specified gender; this is a new controlled language STRUCTURE panel, not an untouched programme-wide identity benchmark. The frozen original R4 model also scored 0/192 on these labels; no newly trained R4 checkpoint was tested. The original unrelated ordinary16 fallback is preserved without rerunning it; no language-wide preservation or fluency has been shown.

A credible geometric binder must learn variable-span actor/source/role relationships, distinguish which predicate is queried, resolve references and compose relations. A fixed BPE offset and positional query-delta are insufficient for these precise controls. The next research candidate should derive this binding from genuine next-token loss, remain target-blind at inference, preserve the ordinary-language gate, and not hardcode these exact prompt grammars or retrofit the failed offset.
