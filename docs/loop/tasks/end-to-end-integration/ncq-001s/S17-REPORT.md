# NCQ-001S.17 | Same-template actor-specific source binding, native CPU

**Disposition: FAIL for dependable reciprocal source binding.** Completed on the authorized Mac with the unchanged frozen V4 prepared operator and the original pinned literal-roles-v2 tokenizer. This is a new synthetic two-fact roster, **not a natural-language capability qualification**. No production inference modification, fitting/optimizer step, transformer, softmax, dense runtime matrix multiplication, GPU experiment or PR.

## Pre-run custody and identity

- Pre-registered complete roster and compiled native instrument in commit `e73f56e41` before any S.17 native sample. Preflight full TRAIN (18 articles, 36 questions) and DEV (6 articles, 12 questions) completed **24/24**, followed by independently committed pre-test seal and source receipts (`28ef797d2`). Original complete source file SHA-256 `e1ec89cc3c51612a3a1fb28a43f2e735744dd1ce2f8ad85886147ad2a49847ed`, sealed full roster SHA-256 `4301d4794c971451b65b8bcac2ade041a8961bbbee32767b294561062b065fa0`, and pre-test manifest SHA-256 `e83e6bdc08ca8e01e45022049d4cdc1526fad2c288926de172133617496ea827`. Only after the preflight seal was committed did the experiment open TEST **once**, processing 6 articles and 12 questions and creating the test-opened lock. Archive under `s17/evidence/` and replay-independent analyzer `s17/analyze.py`.
- Original checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, verified unchanged.
- All 60 questions use exactly **`What did ACTOR carry?`**. Only the actor changes within a passage pair. Fact statements are `ACTOR carried the VALUE.`; source sentence order alternates for even/odd articles. Each answer is an original, unambiguous pinned BPE whole-word token in the visible source passage. Actor and value whole words are disjoint *within* this S.17 TRAIN/DEV/TEST roster, with no missing or ambiguous target source occurrences.
- **Cross-experiment novelty caveat:** The complete S.17 roster is not disjoint from earlier S.13. Actor names `Yara` (S.17 TRAIN) and `Nolan` (S.17 DEV), and answer values `marble` and `chalk` (both S.17 TRAIN), occur in S.13. There is no whole-word actor or value overlap with S.14. Importantly, **none of these four overlap words appears in S.17 TEST**, so the six TEST pairs retain new whole-word identities relative to the earlier synthetic rosters. Byte-BPE fragments and the question/passage templates overlap by design. This limits a claim that *all* S.17 examples are globally unseen. The overlap was detected and disclosed rather than changing the sealed code or selecting different examples after exposure.

## Mechanistic audit

The unchanged native `ButterflyV4Prepared::step_greedy` processes both full ordinary prompts per article. The six native `kv_last.q_out[..64]` snapshots occur at: passage end, first question token, before the actor name, after the actor name, question mark, and final assistant marker. Source keys and original addresses are asserted identical between paired questions. At each snapshot the instrument independently verifies actual native integer all-memory scores, top-eight picks, sorted scores, and `kv_sparsemax` weights. Only after inference are the true gold original source occurrence addresses used to evaluate `Δq=q_A-q_B`, `Δk=k_A-k_B`, exact `i128` directional dot product, offline cosine, source rank and positive source-versus-partner margins.

**Primary gate:** An article is reciprocal-correct only if question A scores its correct source occurrence strictly higher than B's source occurrence **and** question B scores its own source strictly higher than A's. Merely having `Δq·Δk>0` is a weaker paired *relative* preference check, not proof of two correct selections. Correct source in top-eight is also secondary.

## Complete results

| Stage | TRAIN directional >0 /18 | DEV directional >0 /6 | Once-opened TEST directional >0 /6 | Reciprocal /30 |
|---|---:|---:|---:|---:|
| Passage end | 0 (all zero) | 0 (all zero) | 0 (all zero) | **0** |
| First question token | 0 (all zero) | 0 (all zero) | 0 (all zero) | **0** |
| Before actor name | 0 (all zero) | 0 (all zero) | 0 (all zero) | **0** |
| After actor name | 8 | 2 | **4** | **5** |
| After question mark | 9 | 4 | **1** | **2** |
| After assistant marker | 11 | 2 | **3** | **0** |

Strict reciprocal results by original split:

| Stage | TRAIN /18 | DEV /6 | Once-opened TEST /6 |
|---|---:|---:|---:|
| After actor name | 3 | 1 | **1** |
| After question mark | 1 | 1 | **0** |
| After assistant marker | **0** | **0** | **0** |

The same-template control succeeds exactly: the **paired query difference is zero for all 30 articles through the `before_actor` milestone**. It becomes nonzero when the actor name has been processed. At the actor stage, 5/30 previously unseen within-roster articles temporarily meet the stricter reciprocal source condition. **Every one of these five loses it by the final assistant marker**, and only two are reciprocal at punctuation (not necessarily the same cases). On TEST, 4/6 show positive actor-stage paired directional contrast, 1/6 are reciprocal-correct at that stage, then **0/6 at both punctuation and final serving boundary**. Median TEST directional cosine shifts from **+0.1368 at actor end** to **−0.0746 at question mark** and **+0.0127 at assistant end**. This is not monotonic overall; positive paired direction at the final stage is 3/6, but none are strictly reciprocal-correct.

**Instrument erratum:** The archived S.17 implementation supplies `p.delta_key` as its own purported `unrelated` key argument in both preflight and TEST. Therefore fields named `unrelated_key_dot` and `unrelated_key_cosine` are actually **matched-key duplicates** and MUST NOT be treated as independent negative controls. The evidence validator asserts this equality. The valid question-swap sign-flip and question-blind zero-difference controls are algebraic identities rather than randomized statistical checks. This does not alter the native measurements, primary reciprocal metric or custody, but does limit the negative-control claims.

## What follows and what does not

**Supported:** Holding both question templates constant removes the known S.16 first-token template confound. The native query remains **bit-identical prior to the actor**, and actor tokens cause differentiated recurrent queries. In some passages those actor-stage differences briefly favor the correct corresponding source; later suffix tokens change the ranking and **none** of the 30 articles survives the strict reciprocal criterion at the native final assistant boundary. Thus there is a concrete stage-localized *candidate* for lost or transformed source alignment.

**Not established:** Learned semantic actor-to-value binding, model-wide causal erasure, generalization to natural prose, an R4 language breakthrough, or safe inference read-time intervention. Actor-token lengths, actor lexical features and passage order remain confounds. With only six TEST articles and one reciprocal actor-stage win, no statistical significance or robust generalization is claimed. This is a **read-only CPU diagnostic** that leaves all original fact retention, partner/EOS, self-fed generation and native GPU parity gates closed.

The next research step should **not train another adapter on this now-exposed roster**. It should decompose the native actor-stage query change into actor identity, token position, and suffix transitions using paired length-matched actor substitutions and causal recurrent-state controls with a new whole-word-disjoint roster, then determine whether a lawful native key/query learning objective can preserve source-specific information through the actual assistant boundary. Any candidate promotion requires prospective multi-seed train/DEV/TEST with independent controls, GPU/CPU parity, original sourced factual answers through EOS, and unchanged ordinary chat behavior.

## Evidence and reproduction

The committed research includes the exact registered `S17-ORDER.md`, `s17/src/main.rs`, `s17/evidence/S17-PREFLIGHT.json`, original TRAIN/DEV `preflight.jsonl`, single-open `test.jsonl`, immutable `TEST-OPENED.lock`, and independent `s17/analyze.py` output `SUMMARY.jsonl`. The analysis script verifies the sealed roster and source file, source-word overlaps, every milestone, 30/30 native assertions and the one-time TEST lock without running the model again.

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s17/Cargo.toml
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s17/analyze.py
```

Do **not** reopen the archived TEST or treat a repeat as a fresh qualification. The primary `main` worktree, frozen checkpoint, tokenizer and other agent worktrees were not changed.
