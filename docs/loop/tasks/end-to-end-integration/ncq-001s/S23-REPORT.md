# NCQ-001S.23 | Constructive integer-geometric binding, capacity and limitations

**Disposition: CONSTRUCTIVE GEOMETRIC MECHANISM PASS at two facts; generalization to R4 language FAIL/UNTESTED.** This is a standalone, original **known-actor-key integer algebra** demonstration, not a learned language mechanism. It does not modify the V4 model, checkpoint, native serving, tokenizer or other agents' worktrees. Registered order `S23-ORDER.md` committed at `353a1b31b`; executable and codebook seeds pinned at `aae42c1e7` before native test data generation.

## Exact construction

Use 64-dimensional bipolar integer value vectors `v in {-1,+1}^64` and, for each distinct integer actor ID `a`, a deterministic 64-dimensional **signed permutation** `P_a` (a monomial orthogonal matrix, implemented as coordinate swaps and sign flips without allocating/multiplying matrices). Write a source actor/value binding as `B(a,v)=P_a v`, add multiple facts by integer sum `M=Σ B(a_i,v_i)`, and read it relative to a **known actor key** by `U(a,M)=P_a^(-1) M`. The output nearest value is the maximum of 64 original integer dot products with unique seeded value codewords. For one fact, `U(a,B(a,v))=v` exactly. The rowwise signed permutation preserves squared length and has exact integer inverse. Integer summation is source-order invariant. For several facts the other bound values contribute cross-talk, which cannot generally be undone without additional capacity or learned separation.

**Known-key limitation:** The keyed permutation is derived externally from an actor *identifier*, not from the native V4 textual observation. This is a **symbolic known-key oracle** with a geometric binding primitive, and is not a serving-ready learned binding system. No original source address or actor identity from normal language was inferred. This intentionally establishes only whether a lawful integer O(D) binding/unbinding operator *could in principle* support reciprocal retrieval with a fixed-width memory, not whether R4 has learned one. Codebook values are synthetic; success does not imply semantic recognition, fact generation or EOS.

## Registered experimental design

- Dimensions: D=64; codebook: 64 independently seeded bipolar value vectors; 128 distinct actor keys per seed.
- Loads: 1, 2, 4, 8 and 16 distinct actor-value associations simultaneously in a *single* additive memory.
- Seed families: 11, 23, 37, 41, 73, with 256 independently shuffled trials for each seed/load, **6,400 total trials**.
- Every actor in every trial is queried, not just a favorable sampled question.
- Source-order reversal must produce byte-identical aggregate memory and outputs for every trial.
- Controls: question-blind fixed actor `0` decoding, actor-swapped decoding, unique-code and permutation/inverse audits. At load=1 the wrong actor is a separate actor absent from memory.
- Ranks use original exact integer dot products and deterministic earliest-code index ties; no float, matrix multiplication or transformer/softmax. The candidate value codebook is known to the decoder. The frozen code was committed before any native trial result was generated.

## Complete native results

| Simultaneous facts | Complete trials correct | Correct top-one answers | Blind-control top-one | Wrong-actor top-one |
|---|---:|---:|---:|---:|
| 1 | **1280/1280** | **1280/1280** | 17/1280 | 17/1280 |
| 2 | **1280/1280** | **2560/2560** | 70/2560 | 0/2560 |
| 4 | 1148/1280 | 4985/5120 | 113/5120 | 4/5120 |
| 8 | 54/1280 | 7279/10240 | 197/10240 | 46/10240 |
| 16 | 0/1280 | 8040/20480 | 374/20480 | 185/20480 |

All 6,400 source-order reversal checks passed, all 128 actor transformations per seed were exact invertible signed permutations, and each of the 64 seeded values per seed had no codeword collision. All 3 Rust unit tests passed. The native release runner returned success and emitted 6,400 inspectable records. The independent Python validator verified distinct source actors and values, exact denominators, inverse/order requirements and the recorded SHA-256.

**Primary finding:** For two independent facts, known-key native integer geometric binding achieves **100% reciprocal retrieval on all 1,280 trials**, unaffected by fact order, while a fixed-key/blind decoder and actor-swapped decoder do not. For 4 facts capacity remains high but not perfect; at 8/16 facts cross-talk severely reduces whole-memory retrieval. Thus this O(D) primitive constructs the desired relation under known keys at low loads, but memory superposition places substantial limits on general applicability in 64 dimensions. A normal LLM replacement needs learned language-to-key mapping, robust memory separation, long-context retrieval, multi-turn reasoning, ordinary prose and generation.

## Mathematical interpretation and highest-value next step

The construction is a counterexample to the hypothesis that finite 64D integer geometry inherently **cannot** express actor-dependent binding. It does **not** falsify the narrower hypothesis that R4's present learned recurrent geometry fails to encode/unbind the relation. The missing bridge is a native *learned observation-to-key mechanism*: the native actor-conditioned state must induce a compatible geometric transform for **both writing and querying**, rather than externally supplying a stable actor identity. This next step requires training actor-conditioned projection state to produce the same binding key at the source mention and later question, with swapped assignments and actor identifiers held out, while retaining the native original KV reader and causal train/serve parity. The present S23 known-key primitive is an independent **positive control**, not a permitted inferred-source oracle for production.

Avoid directly copying this known-key dictionary into V4 serving. Investigate whether a small structured signed-permutation key can be derived and generalized from the recurrent native state without explicit actor IDs and whether its inverse is mathematically stable under source/value interference. Compare against fully question-blind or actor-swapped negative controls and a truly novel actor/filler TEST population. If the mechanism requires the analyst's actor ID to work, the test remains diagnostic rather than learned capability.

## Reproduction and custody

- Implementation: `s23/src/main.rs`, original immutable seeds and exact protocol `S23-ORDER.md`.
- Native original trial receipts: `s23/evidence/receipts.jsonl`, SHA-256 `ed3657c5ea632ea46841a5c0fb21cd7d85e4da94d49ea41c4d56f3d01f5c7cf1`.
- Independent validator: `s23/analyze.py`; saved exact cohort summary: `s23/evidence/SUMMARY.jsonl`.
- Native run log: `s23/evidence/run.stderr`.

```
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s23/Cargo.toml
cargo run -q --release --locked --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s23/Cargo.toml > /tmp/s23-repeat.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s23/analyze.py
```

No original V4 checkpoint, experimental TEST panel, natural-language model, or existing production code was changed by this S23 experiment.
