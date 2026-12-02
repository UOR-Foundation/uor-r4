# NCQ-001S.15 | Frozen paired-query/source-key directional audit

**Disposition:** **NEGATIVE / retrospective mechanism study.** On the already-exposed synthetic S.14 corpus, the learned R4 native question-direction change did not reliably align with the corresponding difference of original source keys. Native frozen CPU inference and its exact integer KV scoring were used; nothing was trained or changed in the frozen checkpoint, tokenizer, production reader or unrelated worktrees. This is **not a fresh held-out result**, nor an EOS, self-fed language or M2 promotion.

Experiment registration `73129d35d` (`S15-ORDER.md`) preceded this instrument's run. Experiment code `s15/src/main.rs`, original rows `s15/evidence/directional.jsonl`, stderr receipt `s15/evidence/diagnostic-stderr.log`, and independently recalculated summary `s15/evidence/SUMMARY.jsonl`. The roster is **identical** to S.14, verified by comparing the complete ACTORS and ITEMS arrays against `s14/src/main.rs`; the six TEST articles were **previously opened and graded in S.14**. S.15 did re-evaluate them for geometric diagnosis and must not be counted as a second prospective evaluation.

## Geometry and why the control matters

For an ordinary same-passage pair of queries `q_A` and `q_B`, and the true corresponding original-source keys `k_A`, `k_B`, inspect:

\[
\Delta q = q_A-q_B,\qquad\Delta k=k_A-k_B.
\]

The exact unrounded inner product \(\Delta q\cdot\Delta k\) is a relative score-contrast direction:

\[
\bigl[q_A\cdot k_A-q_A\cdot k_B\bigr]
-
\bigl[q_B\cdot k_A-q_B\cdot k_B\bigr]
=\Delta q\cdot\Delta k.
\]

A positive sign means switching questions moved *relative preference* in the correct A-vs-B direction. Crucially, it does **not** imply either question independently chose the correct source, won rank one or passed top eight. Source keys are the exact native integer memory keys from the same passage, asserted bit-identical across both questions. All original `ButterflyV4Prepared::step_greedy` query, top-eight picked indices, original scores and sparsemax weights were recomputed and asserted to match actual native caches for each ordinary prompt.

The final-query versus passage-only query subtraction from S.14 was separately checked. Since `q_pre` is identical across both questions, the **pair difference is exactly invariant under subtracting it**:

\[
(q_A-q_{pre})-(q_B-q_{pre})=q_A-q_B.
\]

All 30 cases satisfy this integer equality and paired dot-product equality. Thus subtracting the shared passage baseline cannot, *by itself*, change the cross-question paired directional contrast before applying additional nonlinearities, clipping or parameter transformations. This is a stronger algebraic conclusion than a mere empirical failure. The S.14 adapted coefficients **can** change the contrast; subtraction alone cannot.

**Negative controls:** swapping A/B questions reverses the contrast sign by construction, and using the same question query on both sides gives exactly zero contrast. Both properties passed 30/30 checks but are mathematical identities, **not** evidence of language understanding. The next-article key difference is used as an unrelated-key misalignment comparison (cyclic next article, including two cross-split boundaries); its sign distribution is not a statistically matched randomization and cannot establish a significance level. No source address or gold role was supplied during native question processing; gold keys were identified afterward solely to grade original source candidates.

## Results, complete denominators

| Original corpus cohort | TRAIN (18 articles) | DEV (6) | Previously opened TEST (6) | Combined (30) |
|---|---:|---:|---:|---:|
| \(\Delta q\cdot\Delta k>0\), correct directional change | **9** | **1** | **1** | **11** |
| Negative directional change | 9 | 5 | 5 | **19** |
| Zero directional contrast | 0 | 0 | 0 | 0 |
| **Strict reciprocal source preference**, both questions | **1** | **0** | **0** | **1** |
| Question A prefers its own source | 11 | 4 | 4 | 19 |
| Question B prefers its own source | 8 | 2 | 2 | 12 |
| Both correct source occurrences individually appear in native source top eight | 10 | 4 | 4 | 18 |
| Median directional cosine | −0.00234 | −0.04938 | −0.12126 | **−0.04786** |
| Next-article mismatched-key contrast positive | 7 | 2 | 4 | 13 |

The raw dot-product sign agrees with the native rounded integer **contrast of both reciprocal margins** in all **30/30** cases. The zero, swap and centered-query algebraic assertions each passed **30/30**. All nondegenerate query/key difference norms and native paired-source parity checks passed. The full 30-row detail includes positive/negative source margins, ranks, cosine values, exact integer dot products (serialized as decimal text to avoid JSON number precision loss), mismatched-key controls and original source steps.

**Interpretation:** The native query reacts to question changes (all `\Delta q\ne0`), and both original answer keys are geometrically distinct (all `\Delta k\ne0`), yet the difference directions point the wrong way in 19/30 historical cases, including five of six DEV and five of six already-exposed TEST articles. This supports an **unlearned or weak relational alignment** explanation on this frozen checkpoint and synthetic roster, not a representation impossibility theorem. The sample is small, synthetic, and previously exposed. The next-article control also shows no special positive enrichment for the aligned pairs; it cannot support a formal hypothesis test.

## Next falsification and research governance

A subsequent NCQ-001S.16 study should investigate *where in the native recurrent timeline* question-specific directional information appears or is lost (actor mention, question-final punctuation, assistant marker), **without fitting to the exposed S.13/S.14 rosters**. Audit paired query differences and source-key contrasts as a function of token step; identify whether the final assistant marker causes convergence, or if the representation already lacks source-specific alignment at the actor mention. Only after a separate prospective TRAIN/DEV/one-time TEST roster and complete preregistration should a new query learning operator be considered. Require native integer CPU/GPU parity and retained EOS, factual-copy and ordinary-conversation controls before anything changes `main`.

## Reproduction

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s15/Cargo.toml
# Retrospective frozen diagnostic only, already exposed corpus:
cargo run -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s15/Cargo.toml -- ~/uor-r4-ncq-inputs/tokenizer.json ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s15-trace.jsonl
# Archived-evidence validation, without executing the model:
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s15/analyze.py
```

Original checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Archived directional output SHA-256 `c563fe1f3ed0f18eff71b2a3668850fa51c808b775c91dc3903397e098763d4f`. No model file was written or tested for an update.
