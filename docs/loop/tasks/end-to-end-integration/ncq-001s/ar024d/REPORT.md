# AR-024d: Original-native gradient directions differ by actor, but fail relational selection

**Disposition:** COMPLETE preregistered, real native WQ/WK original-next-BPE gradient experiment on Wick, native release run exit0; independent saved-only vector/physical-score audit PASS; no trained model in this stage, no checkpoint promoted. Full Combined semantic qualification FAIL.

## Frozen original-native experiment

- Research preregistration committed BEFORE code/inference at 31b8a0522. Standalone Rust harness and Cargo lock committed BEFORE original gradient execution at 10d44f8b8. Rust unit test 1/1 PASS.
- Original frozen UORBFY04 SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original checkpoint still byte-identical. Reserved S21 TEST unopened.
- Exactly 24 historically exposed S49 TRAIN contexts (article0,2,3, two fact orders, value swaps, actor side0/1), grouped into 12 identical-passage paired queries, across ORIGINAL masked hierarchical next-BPE native gradient and original S36 research-only ReadOnly, CopyOnly, Combined prediction-competition modes. 96 genuine original native WQ/WK signed i64 gradient vectors, each length 22,528, 48 paired gradient records. Real native on-Wick release run EXIT0, 146-line immutable original JSONL receipt SHA256 cfd253a19f52c463018ecec2e42e678ee985fbcfae880ba47582bc8aee0f2fde. No optimizer step in AR024d itself.
- For the heldout behavioral comparison ONLY, reuse immutable historical AR024c original-native 64-step model receipts SHA256 11629229ca4e92d427fdbb270042f3652f2cf2455dd0e780eceb7bd72d2c08b2, covering original actor article1,4,5 STRICT (24 full native greedy BPE outputs, 12 reciprocal pairs per arm). Strict actors not used for gradient updates; previously studied elsewhere, not population-blind.
- Original S36 off-support derivatives are RESEARCH approximations, not true sparsemax Jacobians. No physical source address / actor tag is provided to training, no transformer/softmax/runtime matmul or changed production model. Original next-BPE targets are naturally different for paired actor queries, so their gradient differences alone cannot establish whether actor query or changed target identity caused the difference.

## Training gradient contrast and physical-source behavior

| Original next-BPE backward mode | Actor-pair gradient difference nonzero | Example WQWK gradients nonzero | Mean cosine of actor0 vs actor1 source gradients |
| --- | ---: | ---: | ---: |
| Exact original sparsemax backward | 7/12 pairs | 12/24 | +0.20686 |
| ReadOnly off-support | 12/12 | 24/24 | -0.16240 |
| CopyOnly off-support | 12/12 | 24/24 | +0.77348 |
| Combined off-support | 12/12 | 24/24 | +0.77349 |

All 96 signed 22,528D gradients independently rehashed and every paired dot/norm/cosine, integer signed contrast and common magnitude rederived. Paired gradients carry actor-conditioned differences, but actor-conditioned *semantic credit direction* is NOT established by that observation alone.

Original fixed physical source keys were kept identical for paired strict actor queries; score is always actor0-key minus actor1-key, with no change in gold orientation. Original Q64/K64 integer kv_score was independently recomputed on all 5 arms and 12 paired strict episodes each.

| Historical 64-step trained arm | Pairs moving actor-query physical margin in intended direction vs zero | Full reciprocal physical source pairs | Actual real correct strict next BPE /24 | Correct second-presented |
| --- | ---: | ---: | ---: | ---: |
| Matched ZERO | 0 | 0 | 0 | 0 |
| Original native masked-NTP gradient | 5/12 | 0 | 12 | 0 |
| ReadOnly off-support | 3/12 | 0 | 0 | 0 |
| CopyOnly off-support | 8/12 | 0 | 0 | 0 |
| Combined off-support | 8/12 | 0 | 0 | 0 |

The Combined arm meets registered gradient nonzero contrast >=8/12 and signed physical margin improvement >=8/12. It FAILS >=2 complete reciprocal physical source elections (0), >=1 actual correct second-presented native next BPE (0), and unrelated ordinary4 original NTP nondegradation (5,224,707 vs matched zero 5,223,390; +1,317). Preregistered **Combined qualification FAIL**; zero full reciprocal native generated episodes for all arms.

### Explicit post-result exploratory finding: Combined is almost entirely CopyOnly

On the SAME 24 original TRAIN examples, separately comparing full signed gradient vectors across modes gives Combined vs CopyOnly mean cosine **+0.999999925** (minimum +0.999999305), and CopyOnly gradient norm averaging **0.999988** times Combined norm. ReadOnly's norm is only **0.01531** of Combined on average, with mean cosine +0.09683; original native backward gradient norm is only about 0.000644 of Combined on the 12 examples where original gradient was nonzero. These are explicitly POSTHOC calculations, not training-model selection or preregistered qualification gates. Their interpretation is localized: the S36 Combined source gradient is strongly dominated by the copy-derived component on these cases, not genuinely balanced relational read/attention credit.

## Independent scientific audit and decision

Independent Python saved-only auditor verifies all 96 original signed gradients and SHA256; 48 pair cosine/dot/norm and contrast/common exact integer calculations; original model/tokenizer hashes; fixed physical actor0/actor1 source identity under both paired heldout queries; 60 original Q64/K64 pair source margin calculations from immutable AR024c; 120 actual native original greedy/token/loss records; 20 unrelated ordinary text records; and all registered gates. Independent audit PASS, SHA256 8bface355005f84692b3af650458bcd9f627720345de6f251995394ed1e207bd. Does NOT independently recreate original ButterflyV4 full forward, BPTT, or AdamW; those are authentic native original execution receipts, whose saved arrays/results are audited.

**Decision:** It is insufficient to restore nonzero source credit or even to make it actor-dependent. The direction must increase the correct physical source for one query while decreasing it for the other, then improve actual original generated next-BPE and reciprocal episodes, preserving ordinary language. Current Combined S36 training does not do that. The next bounded falsifier should separate the *query intervention* from the *training target-BPE intervention* under an identical passage, measure which physical source gradients actually push, then decide whether geometric relation transport or legal integer JEPA auxiliary prediction supplies the missing state representation. Sealed roadmap AR025/AR026 remains intact; no speculative large training sweep or forbidden architectural fallback.
