# AR-019a REPORT | Scale-resolved geometry responds to token continuity, but does not establish fractal semantics

**Verdict: Bounded scale-dependent geometry observation PASS; simple monotone scaling law, paragraph-scale hierarchy, and improved language generation NOT QUALIFIED.** The experiment ran original native UORBFY04 CPU inference and true original hierarchical next-BPE loss samples, alongside a newly initialized untrained control, not any model training or production changes.

## Negative results first

1. **The response to preserved block length is not strictly monotonic.** Across books 11,84,98,345, the writer-key TwoNN proxy generally moves toward the natural-order geometry as intact token blocks grow, but only **14/20** consecutive block-scale transitions reduce the difference from the natural-order writer value. Reader Q64 yields **13/20**, coarse hidden **15/20**, fine hidden **14/20**. All four books show original-order TwoNN lower than fully shuffled for those representations, but no clean universal scale law or preferred branching factor is demonstrated.
2. **Prediction does not improve monotonically with geometric concentration.** Across four books (1,020 genuine next-BPE predictions per condition), target-free frozen next-BPE matches: original **44**, fully token shuffled **20**, block2 **25**, block4 **31**, block8 **40**, block16 **38**, block32 **42**, block64 **41**, sentence shuffle **42**. The absolute correct next-BPE rate is extremely low, about **4.3%** for ordered prose. None of these results demonstrates useful free-form chat, actor relation, reasoning or long-range linguistic competence.
3. **The actual sampled native next-token loss has inconsistent ordering.** Sixteen preregistered real hierarchical loss samples were computed per stream (64 per four-book condition). Original order sums to **94,584,076**. Full token shuffle is **105,217,117**, but block8 is **108,359,275** and block16 **109,031,520**, worse than the full token shuffle. Sentence shuffling actually gives **84,973,308**, lower than natural order. The future targets differ by condition, so loss sums are not a fixed-target semantic-quality experiment; do not interpret a lower value as better language organization.
4. **The paragraph-scale hypothesis is untestable in this panel.** Each selected 256-BPE excerpt has only ONE mechanically detected paragraph. All four paragraph_shuffled variants are byte-identical to original and explicitly marked NOT EVALUABLE, not 4/4 successful paragraph tests. Sentence group counts **7,6,10,4** allow a bounded word/sentence heuristic, not a grammatical or discourse-level parse.
5. **The word “fractal” still exceeds evidence.** TwoNN, MST and correlation-sum slopes are finite correlated-sample geometry diagnostics, not mutually consistent estimates of a Hausdorff dimension. The known 64D synthetic control from AR018b was strongly underestimated by TwoNN. Trained geometry concentration, block-size sensitivity and local order continuity can all arise without a self-similar recursive linguistic structure.
6. **Untrained control is suggestive but not decisive.** The newly seeded native UORBFY04 untrained model has writer-key TwoNN estimates roughly **28–34** on matched book11/84 sources, versus **7.7–15.3** in the frozen trained counterpart. Untrained natural-vs-token-shuffled results do not exhibit the same consistent low dimensionality. This rejects the simplest hypothesis that the initialized architecture alone forces the frozen ~9D proxy. It does NOT separate language semantics from ordinary learned contraction, parameter norms, tokenizer embeddings and training-frequency effects. Only two books and three conditions were compared against this one seed.

## Exact native execution

The research used the **original immutable AR018b Gutenberg corpus manifest** SHA256 a2415cbc458f487f3aa7be4a3875cbc26bdb8efb3d84b679f2615946bb5bc43d, selecting four documents 11,84,98,345 with exactly the same original 256-byte-BPE token sets and original 16-block/token-shuffled variants as AR018b. The new exact AR019a manifest SHA256 is **3a403942e731041364b834e944abad60b11fa8c623b5ba2cd77b9fb458ffdb60**. All ten variants per book preserve the identical BPE token multiset; new block sizes and sentence groups use frozen deterministic integer shuffle seeds, never future targets or source addresses.

- Original trained/frozen UORBFY04 SHA256 **672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e**; original ByteBPE SHA256 **a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377**. Both remain untouched on Wick.
- A separate structural control was initialized by original ButterflyV4Model::new with seed 19,019,019, original config, vocab permutation and enabled KV/copy/lookback components, but NO original learned parameters. Only original, fully shuffled and block16 variants from books11/84 were evaluated under that untrained model.
- Actual original native execution **46 independent streams × 256 token steps = 11,776 steps**, every input comparing reference versus optimized prepared: original target-free greedy BPE, 1024D coarse/fine hidden, recurrent carry, full original KV physical memory and candidate-to-next-step writer key lag. No parameter update or saved random checkpoint.
- **736 fixed-position native original hierarchical next-BPE loss measurements** through the existing research_native_target_loss_probe on copied causal sessions, selecting the next BPE only for the original lawful prediction loss. No gold source address enters the original model's forward selection.

## Measured scale curve (finite TwoNN proxies only)

These numbers are medians of four **document-level** original native 256-state estimates; do not treat them as exact dimensions or population parameters.

| Input condition | Writer K64 | Reader Q64 | Coarse hidden 1024D | Fine hidden 1024D |
|---|---:|---:|---:|---:|
| Fully token shuffled | 13.92 | 14.12 | 14.48 | 14.75 |
| Blocks of 2 intact tokens | 12.36 | 13.07 | 13.47 | 13.48 |
| Blocks of 4 | 11.13 | 11.21 | 11.59 | 11.57 |
| Blocks of 8 | 10.45 | 10.49 | 10.75 | 10.80 |
| Blocks of 16 | 10.80 | 11.60 | 11.00 | 11.00 |
| Blocks of 32 | 9.78 | 10.55 | 10.18 | 10.21 |
| Blocks of 64 | 9.80 | 9.91 | 9.75 | 9.80 |
| Sentence-order shuffle | 9.78 | 10.52 | 10.61 | 10.57 |
| Natural original order | **9.47** | **10.00** | **9.82** | **9.78** |

For writer K64, the full-shuffle-to-natural difference is **4.45** TwoNN units; retaining 8-token blocks brings the median to 10.45, close to but not identical to original 9.47. Preservation of short-scale contiguous token sequences accounts for much of the effect. Yet block16 increases the writer estimate slightly to10.80, while block32 and block64 are both about9.8; no strict monotone law or distinct Sierpiński recursion emerges.

The original AR018b four-book ordered and block16 native streams were independently repeated: **2,048 exact source, writer key, Q64, hidden-state and generated BPE receipts**, and **32 original MST/TwoNN/correlation/lag results** matched the previously committed evidence exactly. The separate Python auditor also independently recomputed three complete 256-point writer TwoNN values and a low-n Kruskal MST against the Rust Prim result. These controls reduce the risk of silently changing the estimator or model between units.

## Native prediction outcomes

| Condition | Correct frozen next-BPE (out of 1,020) | Total sampled native next-token loss (64 probes) |
|---|---:|---:|
| Original | **44** | 94,584,076 |
| Fully shuffled | 20 | 105,217,117 |
| Block2 | 25 | 98,830,165 |
| Block4 | 31 | 97,698,940 |
| Block8 | 40 | 108,359,275 |
| Block16 | 38 | 109,031,520 |
| Block32 | 42 | 101,645,132 |
| Block64 | 41 | 100,978,084 |
| Sentence-order shuffled | 42 | **84,973,308** |
| Paragraph-order shuffled | 44 | 94,584,076 (IDENTITY sham, NOT EVALUABLE) |

The untrained control performs near zero correct BPE on its two chosen books, with much larger original hierarchical loss than the frozen trained checkpoint under identical sources. This is a sanity check for learned predictive information, not validation of a successful frontier language model.

## Source custody, verification and limitations

- Full actual original native gzip SHA256 **da9614522ecbd2b3fae0ba65850aa767d91ae37a74d80bcb2533d8713e416711**, partitioned by source book into four independently gzip-compressed archival files, each below GitHub's 50 MiB warning threshold. The reconstruction script reassembles the original full gzip **byte-for-byte**. Prior original AR018b source and its failed actor-generation findings remain unchanged.
- Offline Rust metrology **234 metric records + seal/summary**, SHA256 **2ba1d6db9dbf61521363e21c7181e8e3ea5e3e6ba1bce81b233932298c870542**. Includes four-seed MST energy slopes, TwoNN, correlation slopes, temporal lags and a coordinate-shuffle control for each 46 native stream, with four known synthetic fractal/Euclidean clouds. All large matrix-like offline distance calculations are outside native runtime.
- Independently authored saved-only Python audit **PASS**: all original and new manifest SHA custody, all deterministic token group permutations, 11,776 actual native token IDs, writer lag and target-free BPE grading checks, 47,104 native vector dimensional checks, 736 original true-loss sample splits, **2,048 original historical state replay checks**, **32 historical metrology replay checks**, independently recoded TwoNN for three source populations and an independently recoded Kruskal MST for the native writer keys. This auditor does **not** load original learned checkpoint weights or rerun full trained BPTT; its source-labeled correctness assertions are not external independent peer review.
- Native research tests PASS, original UORBFY04 139/139 native library tests PASS, normal no-research-feature production build PASS. The original Mac host still has limited free disk; only experiment-owned scratch resources may be removed after published checksums.

## Research disposition

**AR-019a supports a graded local-continuity effect in R4's learned representation, but rejects automatic promotion of an inferred fractal/semantic hierarchy.** The newly initialized architecture control suggests learning matters, yet the lack of strict per-document scale monotonicity, incompatible native BPE loss rankings and no valid paragraph controls prevent selecting a uniquely correct recursive observer scale.

**Next suggested AR-019b (not executed):** use substantially longer excerpts with true multiple paragraphs and independently defined sentence/paragraph boundaries, document-level replication, a matched **parameter-statistics or early-training checkpoint control** to distinguish learned geometry from simple contraction, and an original-native relation-to-token test that forces preservation of actual actor roles across scales. Only after that should a learnable multiscale quaternion observer operator be introduced in a research-only branch, with correct reciprocal actor/value source election, original target-free emitted BPE, ordinary language nondegradation and native integer CPU/GPU/WASM qualification as gates. Do not abandon the original geometrical charter or allow a good TwoNN curve to mask AR017's failure to generate correct actor values.
