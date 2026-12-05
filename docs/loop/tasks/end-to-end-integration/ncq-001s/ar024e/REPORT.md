# AR-024e: Native factorial query/target gradient decomposition

**Result:** COMPLETE original-native on-Wick experiment and independent saved-only audit PASS. Registered full Combined mechanism diagnostic FAIL. Zero optimizer updates; frozen model, production runtime and S21 TEST untouched; no checkpoint promoted.

## Frozen provenance

- Protocol committed before source/inference: 7e27bce04. Native Rust research executable and manifest committed before original run: 946796982. Original release run exited zero; targeted compile/test PASS.
- Frozen UORBFY04 SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Exact same checkpoint verified after experiment, S21 TEST sealed.
- S49 historical source articles 0,2,3, both fact orderings and value swaps, 12 fixed identical factual passages. For each, query actor0 or actor1 and separately supervise either original factual value BPE0 or BPE1. Four factorial cells per passage, two intentionally FALSE-target cells for diagnostic contrast only, never promoted as valid training cases. Both actor queries are causal original dialogue prefixes. Four modes: ORIGINAL ButterflyV4Model original masked hierarchical BPE loss/backward, S36 research-only ReadOnly, CopyOnly, Combined off-support source-score surrogate. These S36 gradients are not the true singleton-sparsemax Jacobian.
- 192 native full signed i64 WQ/WK gradient vectors of 22,528 dimensions, 48 complete factorial calculations, immutable 242-record JSONL original receipt SHA256 **08a3314d7f9b3eecd5d3116740c97602abad62966620492448c3c77f4f7bbcbf**. Zero AdamW updates, no strict actor gradient, no model modification. The 96 naturally correct diagonal gradient SHAs and native masked BPE losses exactly match earlier immutable AR024d original run SHA256 cfd253a19f52c463018ecec2e42e678ee985fbcfae880ba47582bc8aee0f2fde.

## Factorial query versus target effects

For original integer source gradient G(q,y), with q=queried actor and y=supervised next-BPE target, the query main-effect vector (times two) equals G(1,0) - G(0,0) + G(1,1) - G(0,1). The target main effect equals G(0,1) - G(0,0) + G(1,1) - G(1,0). Interaction equals G(1,1) - G(1,0) - G(0,1) + G(0,0). The independent auditor directly reconstructs exact signed vectors, hashes and squared norms.

| Mode | Nonzero query effect, pairs /12 | Query squared norm greater than target squared norm, pairs /12 |
| --- | ---: | ---: |
| ORIGINAL exact native sparsemax backward | 7 | 5 |
| ReadOnly surrogate | 12 | 0 |
| CopyOnly surrogate | 12 | 12 |
| Combined surrogate | 12 | 12 |

**The narrow confound from AR024d is resolved:** copy and Combined gradients genuinely depend on query text even when the BPE training target is fixed. They are not exclusively target-label effects. Query sensitivity alone, however, is NOT physical actor-to-object semantic binding.

## Registered Combined-vs-CopyOnly independence gate FAIL

Combined's query effect is essentially the SAME direction as CopyOnly's: 12 paired original query-effect vector cosines all greater than 0.9999995, mean **+0.9999998509495236**, and CopyOnly query-effect norm averages 0.9999907 times Combined. Thus **0/12** passages meet the registered Combined-vs-CopyOnly query-effect direction cosine under 0.95 requirement.

The three preregistered gates: Combined query effect nonzero on at least 8/12 **PASS (12/12)**; query effect norm greater than target effect at least 8/12 **PASS (12/12)**; materially distinct query-effect direction versus CopyOnly on at least 8/12 **FAIL (0/12)**. Full diagnostic **FAIL**. No surrogate source-selection or semantic model qualified.

Historical actual AR024c strict physical and generated behavior is unchanged and separate: Combined after 64 native AdamW steps improved actor-pair margin separation on 8/12 but got **0/12 correct reciprocal physical source selections, 0/24 correct native heldout next BPE, and ordinary4 masked NTP increased 1,317** relative to matched zero. AR024e did not retrain or reread these strictly heldout contexts.

## Independent audit and next action

Original independent saved-only Python verifier recomputed all 192 original signed 22,528D gradient hashes, all 48 query/target/interaction integer squared norms and full vectors, matched 96 natural diagonal source gradient hashes and true native masked next-BPE losses to original AR024d evidence, and independently evaluated all registered gates and Combined-versus-CopyOnly vector cosines. Audit PASS, SHA256 **fb2a26004e3dd61f2e2de6d391b0efc6586d74a3d5bab5be3420d9c76bf7e3f9**. It does NOT independently implement original full ButterflyV4 forward/BPTT or AdamW; it audits the genuine original native outputs and exact saved integer arithmetic.

The live model is not only starved in singleton-support cases: when off-support credit is restored, the dominant native gradient points through copy competition, not a sufficiently independent relation-sensitive read representation. Do not tune magnitude or claim query detection is semantic reasoning. The next research should test a learned native relation transport at fixed physical memory identities, informed by the sealed AR025 sphere/chart controls and AR026 integer JEPA objective only if each contributes reproducible correct-source discrimination, real native generated reciprocal answers, and ordinary-language preservation. No transformer, softmax, dense runtime matmul, source-index oracle or model promotion.
