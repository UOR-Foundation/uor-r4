# AR-016 REPORT | All-source geometric credit support exists; actor-conditioned relation and next-BPE learning still absent

**Disposition: completed ORIGINAL NATIVE Mac CPU read-only geometric source/value experiment, independent Rust audit PASS.** Registered full-source integer coverage maps every original memory value into nonzero lexical support and has two-sided finite score sensitivity for all originally zero-sparse-support entries. **But source discrimination and real generated language remain incorrect**, and no actual next-BPE loss gradient or new trained decoder was tested.

## Negative findings first

1. **All-source support does not repair actor/relationship discrimination.** On **48 historical actor queries** (24 TRAIN article0/2/3 + 24 historically exposed gradient-unseen article1/4/5), original correct actor-associated physical source preference is **23/48**. The new monotone normalized source weights preserve exactly the same 23/48 correct source preference; **zero complete reciprocal actor-source pairs** across the 24 source passages. The original first physical source wins 23/24 TRAIN queries and 24/24 strict queries. A coverage operator is not a semantic relation-binding mechanism.
2. **The correct next token is not newly generated.** The original frozen native reference still produces **0/48 correct generated next-BPE tokens** in this historical actor panel. AR-016 does not install a new native output head or reader to generate another BPE; source-value support and original tokens are evaluated read-only. Any assertion that all-source support improves generated language would be false.
3. **True next-BPE credit is NOT established.** The registered `±1024` exact integer perturbation is applied **directly to one original frozen source score** as a mathematical finite-difference input, not through a learnable original WQ/WK parameter or true next-BPE loss. The experiment shows score-to-weight responsiveness, **not** `d(nextBPEloss)/d(weight)`, a successful gradient to a previously unselected key, or a learned actor-specific frame.
4. **There is no learned joint source-to-lexical output competition.** Every original physical value token receives nonzero Q15 lexical weight through the proposed map, including the correct value. That only represents possible evidence. It does not cause the correct coarse/fine output to win against the pretrained raw lexical prior observed in AR-013. The latent actor discrimination and output gating problems remain separate unresolved qualification gates.
5. **Full support has a cost and a domain boundary.** The research normalizer explicitly refuses more than **64 original visible source entries** or any Q15 normalization that rounds an entry to zero. In this 48-row sample the original memory has **30–34 entries**; production can require larger or different contexts, additional heads, advancing cursors and performance qualification. Deterministic largest-remainder ties use physical index, so the full end-to-end operator is not proven permutation-equivariant under arbitrary source reordering.
6. **No new blind or ordinary-language preservation result.** The 24 strict query identities were excluded from AR-016 optimization because **no optimization occurred**, but were exposed in earlier studies. Original ordinary4/16, S.21 TEST, new actor/phrase transfer, CPU/GPU/WASM parity and native end-to-end next-token training are **NOT RUN** for a changed model.

## What was executed natively, without a source oracle

AR-016 reloaded the genuine frozen UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and matching ByteBPE tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` on the Mac from preserved originals on Wick. It decoded and re-encoded the model to the same original hash, without saving any new checkpoint. Each of the 48 original question prefixes ran **both** original `ButterflyV4Model::step` and optimized `ButterflyV4Prepared::step_greedy`, asserting exact greedy, coarse/fine hidden, recurrent carry and **full physical KV memory** parity on every input token. All original source keys and source value tokens came from actual `KvMemory`, with the original one-token delayed writer `entry_step` checked.

For each final query Q64, the Rust harness scored **every visible original key** using original native `kv_score`; it did not inject an actor source, replace a memory value, or supervise a source address. It then computed the registered rank-free Q15 source coverage:

`u_e = 65536 + z_e - min(z)`, `w_e = floor(32768*u_e/sum(u))`, with the remaining Q15 mass allocated by descending exact fractional remainder, ties by original physical index.

The same weights were mapped from **the actual stored memory value token** through the original native `vocab_perm` to its coarse/fine lexical slot. The `expected` BPE and actor-associated source steps were used only for offline scientific grading. See `LAW.md` and `ORDER.md` for exact numeric gates, including input overflow/length refusal.

## Measured native original source-support results

| Native frozen panel | Historical TRAIN24 | Historical strict24 | Total |
|---|---:|---:|---:|
| Original original memory key/query examples | 24 | 24 | **48** |
| Visible original physical entries | 780 | 744 | **1,524** |
| Entries with positive original sparsemax weight | 39 | 41 | **80** |
| Entries without positive original sparsemax weight | 741 | 703 | **1,444** |
| Entries with positive AR-016 full coverage | 780 | 744 | **1,524** |
| Correct actor source positive under original sparse read | 4/24 | 0/24 | **4/48** |
| Correct actor source positive under new coverage | 24/24 | 24/24 | **48/48** |
| Correct actor source *preferred over its rival* | 11/24 | 12/24 | **23/48**, unchanged |
| Correct reciprocal source pairs | 0/12 | 0/12 | **0/24** |
| Correct original generated next-BPE | 0/24 | 0/24 | **0/48** |

All previously zero-sparse-support original entries have a **nonzero exact coverage-weight response in both signs** of the registered `±1024` single-source score perturbation: **1,444/1,444**. All 48 correct-actor source entries respond in both directions, whether they were previously sparsely selected or not. The Q15 source weights across 48 rows range from **604 to 1,968**, and the correct physical actor-associated source weights range from **761 to 1,531**, median **1,202.5**. In each of the 48 rows the actual target source value exists in original physical memory and now has positive source-token lexical mass. All weights sum exactly to 32,768 per query, and all coarse/fine mass partitions are exact.

**Interpretation:** AR-016 has demonstrated a *necessary ingredient* for future source-address-free finite credit: even a previously unselected source can influence a continuous-in-score integer-support representation. But all-source positive mass is not actor discrimination, and a synthetic source-score perturbation is not an actual next-token backward update or a correct word.

## Exact native geometry checks

- **12,192/12,192** original native integer key/query scores and full-source weights preserved under the eight common exact Q8 quaternion transformations. No transformed Q15 coordinate clipping.
- **1,524/1,524** known independent reader-i/writer-j frame tests restored original native source scores and all-source weights with relative quaternion transport. These are known synthetic frame labels, not inferred contextual frames.
- **1,524/1,524** source score-offset controls `z_e+250000` preserved weights bit-identically.
- **3,072/3,072** original coarse/fine value-mass checks (48×64) PASS. Original source token `v_e` rather than the future correct answer supplies every value slot.
- **48/48** native original model reference/prepared per-prefix parity, and original physical predecessor writer provenance source keys checked.

## Evidence, independent audit and scientific limits

- One original Mac CPU native experiment, **50 original JSONL records** (one immutable model/source seal, 48 all-memory original cases, one aggregate), SHA256 `f8dff00d869b0e12cd4b111134471e44e6782a26f419542b565be47748c65d04`.
- A separately authored, saved-only Rust auditor loads the original AR-016 JSONL **plus exact pinned prior original AR-009 74-row native evidence** SHA256 `ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1`. It independently recomputes all **1,524 original integer KV scores**, the actual original top-eight and sparsemax-positive supports, all Q15 remainders and coverage, `±1024` finite differences for every source, all Q8 and offset controls, original physical stored value coarse/fine mass, and cross-checks **24/24** original TRAIN frozen Q64/key/source-score/writer-step/greedy receipts from AR-009. Verdict **PASS**, original saved-only audit SHA256 **`12791d275aa79f0162382c7dbab7b91e252d7df41f5dd5fb20ada5ab19d1148a`**. The auditor does **not** decode model weights, evaluate new next-BPE loss, or qualify generation.
- No model/codec/tokenizer/production native code path was modified in AR-016. **5/5 standalone research regression tests PASS**, **139/139 original native library tests PASS**, and the original production native build with `--no-default-features` PASS. Two full original frozen Mac native runs and two independently repeated saved-only Rust audit runs were **byte-identical**, not merely semantically equivalent. Reused the existing S59 Cargo target; no additional large cache.
- Original historical TRAIN and STRICT actor identities are not fresh-blind. Reserved S21 TEST and extra article6 were not accessed. The full-support research primitive was kept separate from native serving and no original model weights were trained or promoted.
- Internal adversarial critique is recorded in `REVIEW.md`, not a separate external fresh-context PR reviewer. A genuine exact-head independent review remains required.

## Decision: positive source-coverage law, failed semantic/learning qualification

**AR-016 passes the native original all-source score-to-weight/lexical-mass reachability design gate and explicitly does not pass the actual next-token credit, semantic actor-relation, or generated-language gate.** This matters because it distinguishes two problems that AR-015 conflated: missing support may be made address-free and score-sensitive without solving why the model queries the wrong source or why the output head prefers unrelated coarse cells.

**AR-017 proposal, not executed here:** Build a bounded original-native **loss-coupled** full-support source-to-lexical read prototype that replaces the sparse final read in research only, preserves all memory value tokens and writer lag, and uses genuine original next-BPE loss under strictly no-source-address inference. Measure whether real finite score/parameter perturbations produce changes in the true hierarchical next-BPE loss for currently excluded sources. Do not start extended optimization until this **actual loss-credit gate** passes; then demand a learned actor-conditioned representation that improves real reciprocal generated BPE on freshly defined identities and preserves ordinary4/16. The all-source floor and original raw coarse prior cannot be assumed to solve language by themselves.
