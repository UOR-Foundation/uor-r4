# AR-025: Spherical-to-Euclidean chart and fractal controls fail native semantic qualification

**Disposition:** Completed offline Wick analysis of original native geometric states, independently audited. Original model untouched, no optimizer or serving update, sealed S21 TEST unopened. Registered neighborhood preservation and semantic gates FAIL. Neither a language fractal dimension nor a spherical-to-Euclidean dimensional collapse is established.

## Provenance and the separately sealed corrective replay

Original protocol committed e2912ef1c BEFORE executable. Original analysis implementation pinned 1ab244775, then executed once over immutable original AR021 native Q/K states. Its first result SHA256 50084240004af9503acbd2c8bea3ecdc88b2002bde6b5f7601d8058c41ec5907 was INVALID for all top-k neighbor retention: it set self-distances to infinity and then accidentally dropped the closest legitimate neighbor, using neighbor ranks 2 through k+1. The independent checker caught this error BEFORE PR publication.

The defect and the exact one-line repair were separately preregistered in correction decision ddc453232. The repair was independently pinned in 8e75d7560, then all source data, threshold and deterministic random seeds were unchanged for one corrected rerun. Original invalid JSON is retained under evidence/ar025-original-neighbor-indexing-invalid.json. The corrected authoritative result is evidence/ar025-results.json, SHA256 af62460992d370edc5b2d6a452fd13603d387fec545dcac66d66d88032d0c169.

Frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377; source original AR019j native BPE/input receipt SHA256 dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a; original AR021 state archive compressed SHA256 bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8 and decompressed SHA256 b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198. All independently rehashed. Exactly 192 existing original causal native prefixes and 8,208 prior original token steps with recorded reference/prepared equality and physical one-step writer lag. This analysis did not rerun original native inference or backpropagation.

## The geometric operation: invertible stereographic chart after lossy coordinate drop

Normalize native 64D Q/K to S63, select first3 coordinates or the preregistered alternate basis 17/33/49 and normalize to S2, then stereographic map (x,y,z) to (x/(1-z),y/(1-z)); exclude denominator below 0.05. Inverse map restores the retained S2 coordinates. All float64 arithmetic is OFFLINE metrology, never inserted into native integer serving. Q15 rounding of chart coordinates is a separate finite-precision error control.

| Original physical population and registered basis | 64D to S2 true top-5 neighbor overlap | S2 to Euclidean chart true top-5 overlap | Near-pole exclusions |
| --- | ---: | ---: | ---: |
| Final native query Q64, first3 | **18.75%** | **96.04%** | 0 of 192 |
| Query Q64, alternate | 21.29% | 89.43% | **52 of 192** |
| Last physical writer K64, first3 | 21.27% | 93.29% | 19 of 192 |
| Writer K64, alternate | 22.30% | 93.30% | 1 of 192 |

Max float64 inverse stereographic reconstruction error is less than 9e-16 over all nonexcluded S2 states (first-basis query 3.68e-16). The Q15 chart adds finite median error, around 1e-6 to 1e-5. Original Q64 first-basis TwoNN proxy 1.800 on S2 versus 1.798 on chart, consistent with invertible charts not changing local intrinsic dimension. Stated differently, THE DIMENSION-REDUCING PROJECTION destroys original 64D information; the subsequent invertible spherical-to-Euclidean chart largely preserves local neighbors of the already-reduced state.

Registered >=90% original64 top5 neighborhood preservation FAIL (18.75%). Registered >=99% float64 inverse within1e-8 PASS.

## Synthetic fractal and packing calibration, fixed seed 25025, n=512 each

| Sample | Reference dimension | TwoNN finite estimate | MST finite estimate | Correlation finite estimate |
| --- | ---: | ---: | ---: | ---: |
| Sierpinski gasket chaos game | log3/log2 = 1.585 | **1.564** | 1.642 | 1.547 |
| Uniform square | 2 | 1.914 | 1.900 | 1.841 |
| Uniform cube | 3 | 2.825 | 2.828 | 2.580 |
| Independent 64D uniform | 64 | **32.319** | Not evaluable | 20.955 |
| Native K64 coordinate-shuffled | 64 ambient, intrinsic unknown | 24.800 | Not evaluable | 15.271 |
| Finite 143-circle Apollonian-inspired sample | Infinite gasket ~1.3057 not directly applicable | **0.944** | 1.209 | 1.186 |

Finite Apollonian control is a nonoverlapping finite-circle construction sampled using radius-squared weights from circle circumferences, NOT the mathematical infinite-limit invariant measure. It cannot validate the infinite Apollonian gasket dimension. The high-dimensional and finite-packing controls reveal strong finite-sample estimator biases. Embedded Sierpinski and square points return to their original 2D coordinates under stereographic inverse/forward within 1e-15 without a dimensional collapse. These controls do not establish that natural language has fractal semantic topology.

The originally registered tangent/equal-angle alternative local chart is UNMEASURED, not declared a pass. Fixed first3/alternate stereographic projections, Q15 rounding and synthetic metrology WERE measured.

## Native factual relationship test (read-only)

Original AR019j six source-grammar panels, 4 actor tuples x 2 fact orders x 2 object swaps, give 96 original same-passage paired actor queries. For each, original native frozen BPE targets identify two unique physical source object entries ONLY in offline grading, never in source training/inference. Original native physical preference uses original integer kv_score(Q64,K64). The 3-coordinate S2 proxy uses geodesic-equivalent unit-sphere chord distance between the frozen query and the same two physical writer keys. This proxy is NOT an original native emitted answer and no model learns it.

| Metric | Complete reciprocal pairs |
| --- | ---: |
| Eligible same-passage actor pairs | 96 |
| Actual original full64 KV physical score preference | **0/96** |
| New chart-proxy offline physical preference | **3/96** |
| Original native actually generated two correct next-BPE answers | **0/96** |

Chart proxy source preferences: 2/16 on pronoun_reference and 1/16 on variable_clause, zero in the other four panels. No actual generated second-fact or reciprocal language competence is demonstrated, and the chart proxy cannot replace original model inference. Full registered semantic gate FAIL: original-neighborhood retention and original-native generation both fail.

## Independent audit and scientific decision

An independently written standard-library Python audit rehashed model/tokenizer, original AR019j and compressed+decompressed AR021 true native states, reproduced all FOUR original64/S2/chart top5 overlap measures with its own nearest-neighbor loops, inverse chart error, all SIX original actor-query panels and 96 original physical source key-pair identities, chart proxy elections and original generated BPE outcomes. Independent audit PASS, SHA256 c6978fafa2f35931effd3ae588acb80831d021fb6fec52bd8ca34ef808589dd8. It sanity-checks synthetic calibrations but does NOT independently regenerate all synthetic samples, independently recalculate original whole-model native forward/BPTT, or prove Hausdorff dimensions.

**Verdict:** An invertible stereographic chart from retained S2 into R2 works as expected, but dropping R4's native 64D query/key representation to three fixed coordinates loses roughly four fifths of its local neighborhood structure. Sierpinski and Apollonian controls do not establish linguistic fractal packing, and the original model still fails every reciprocal generated answer. AR025 naive chart/collapse mechanism is REJECTED for serving/promotion.

Next step under the sealed roadmap: investigate capacity-matched learned relation-preserving S3/Hopf transport versus full64 and norm-matched coordinate/random controls; require true causal original next-BPE supervision, strict actor-source reciprocity and ordinary-prose nondegradation. AR026 integer JEPA remains a hypothesis, NOT permission for a CE/float Adam/transformer fallback.
