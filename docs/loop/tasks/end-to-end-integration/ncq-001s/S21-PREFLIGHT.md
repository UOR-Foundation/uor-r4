# NCQ-001S.21 | Throughput-limited TRAIN/DEV preflight, TEST unopened

**Status: INCOMPLETE by bounded-resource decision; not a trained-model result.** The full literal actor/value roster and native integer training instrument were committed as bc2ce63d3 before any S21 data was replayed; the experimental contract was committed as 49cec6647. All 60 original source-value words are BPE-atomic and all 60 actor names and 60 values are unique and whole-word disjoint from S13, S14, S17, failed S18 and S18b. The original model and tokenizer files were not altered. No production model, checkpoint, GPU path, main checkout or previously sealed evaluation was modified.

TRAIN preflight was launched on the Mac using the fixed 18 TRAIN articles/72 questions and 6 DEV articles/24 questions (both source orders). The live research executor performed original frozen DEV replay and printed exactly one complete frozen baseline row before it became CPU-bound in repeated full-prepared-model construction and per-example full native replay. Its initial baseline result is immutable in s21/evidence/preflight-baseline.jsonl:

- Frozen DEV 6 articles / 24 query-source evaluations: **strict source reciprocal success 0/6 articles**, **rank one 0/24**, **gold in original-passage top-eight 19/24**, mean original-source rank **5.583333333333333**.
- No selected aligned, exchanged or disabled-credit training epoch was output, and no optimizer-trained candidate has been qualified or graded.
- The running experiment was deliberately stopped after over two minutes of native CPU load; the resulting shell process has been verified absent.
- The output scratch directory had **no TRAIN-DEV-LOCK.json** and **no TEST-OPENED.lock**. No TEST article was evaluated in this experiment.

The executable is source-controlled and passes its two Rust structural tests (distinct roster and integer square root), but this does **not** verify its integer update matches the private canonical native AdamW implementation. The stand-alone research optimizer is intended to be WQ/WK-only; no valid optimizer parity claim is made. The reported frozen DEV baseline uses exactly the existing ButterflyV4Prepared native integer reader. **Do not claim any trained capability, measured improvement, or prospective TEST success.**

## Next meaningful repair

The computational bottleneck is repeated full state/token replay and full prepared-model reconstruction inside the inner optimization loop. First design a bounded instrument with a precomputed **frozen trunk activation and original source-key projection cache** only where the cache remains mathematically valid when WQ/WK is updated. Because KV residual feeds back into the recurrent state, naive reuse of fully computed native states across updated parameters would break train/serve causal parity. Prefer reducing the prospective training panel, employing an explicit time/step budget and training progress receipts, or instrumenting the actual native training path in one batch without recomputing all layers. Ensure the optimizer update exactly matches native AdamW, and register that new instrument and any new prospective roster as a distinct S21b experiment. Do not alter this incomplete run's sealed contract or open its reserved TEST until a valid training result exists.

S20 PR #4396 was independently confirmed **MERGED** at commit e2e248857a47a6e262f9e329d467ed2d2fed03c0. S21's incomplete preflight is not merged or released to production.
