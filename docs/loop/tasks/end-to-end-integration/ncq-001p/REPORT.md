# NCQ-001P: Multi-token causal source-provenance transition census and native cursor controls

Status: **PASS_NATIVE_TRANSITION_CENSUS; PASS_FROZEN_SERVING_PARITY; PARTIAL_NOVEL_WORD_RECOVERY; FAIL_ORIGINAL_FACT_RETENTION; FAIL_INDEPENDENT_TRANSFER; NO_MODEL_PROMOTION**.

Date: 2026-12-01. Owner ARM64 Mac, isolated worktree `~/uor-r4-ncq-006b`, pinned base source `e6b4cab2c3a079368466d0499a919d96900ea7fb`; canonical GitHub repository **UOR-Foundation/uor-r4**. D84-style finite local CPU research; no D94 GPU model qualification, production release or original-checkpoint mutation.

## Frozen input contract

- Retained Gate0c checkpoint SHA-256: `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`.
- ByteBPE tokenizer SHA-256: `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.
- Gate0c A/B data SHA-256: `e294e630e655c69be32b6bf094255550651f25fbbdfde3e47abee20bec7f5e5d`.
- Gate0d P/M/W data SHA-256: `71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96`.
- Additional Gate0e Q dataset SHA-256: `49ba139f222e304b14e6fd5611cc681fa3db7cf1dfa9823956c36e29abdf11f`.
- Original frozen Gate0c serving replay digest: `00ba33ce4988e58574a6cc053e1fd3d5c913c978baff879baee7f344b16434d6`.
- The original frozen Gate0c B replay is 59/64 exact facts, 64/64 partner replies, 128/128 natural EOS. P (prose), M (novel single word), W (novel multiword), Q (additional prose) each contain 64 original/edit conversations.

## Read-only per-token transition census

A gated `R4_NCQ_TRANSITION_TRACE` diagnosis replays self-fed emitted tokens through a second native fast session. At every emitted token it records the input/predicted next token, current sparse query picks and weights, previous advancing-copy votes, current cursor positions and weights, native gate, source address, prompt-token occurrence count and (for diagnostics only) whether the source lies inside the project-provided source-value span. The expected first-turn reply is used **only to classify the observed states**, never as an inference-time gate, source hint or target-token forcing. Labeling of a value-token step requires the self-fed prefix to match the expected reply through that token, so after-divergence generated text is not falsely labeled as a correct value continuation.

The initial M 16-dialogue sample traces the registered docs 0, 1, 14 and 15, both turns: 68 emitted-token transition rows (38 first-turn, 30 partner-turn). Existing unconditional advancing copy activated a cursor in 44 rows, and 41 of those active cursor rows pointed entirely outside the project's source-value span. All 13 partner-turn cursor activations in that sample were outside the source-value span. Among correctly self-fed expected-prefix states, 17 frame-token transitions and 4 value-token transitions had active cursors. These are descriptive frequencies on a **small selected sample**, not estimated causal effects over the full corpus.

The live-query disagreement trace at M doc 0 shows an exact native conflict: after the assistant emits ` wrote`, the old cursor votes Q15 32768 to copy ` one` from the prompt's frame, while the *current* sparse query votes Q15 32768 for the source-value token ` n`. The unconditional cursor's priority causes the incorrect ` one` next token. Other cursor errors also follow source-frame text, including during second-turn partners.

## Three bounded native transition rules, no answer-token oracle

All arms start from the original frozen checkpoint, use the original tokenizer, enable only in-memory experimental flags and use the unchanged self-fed native client. The extra flags are **not serialized in UORBFY04** and default to false on checkpoint load; `KvMemory.prompt_boundary` defaults to zero. The prompt boundary is known to the serving decoder; no label identifies the ground-truth source-value span for any candidate.

1. **Query-disagreement veto** (`R4_NCQ_QUERY_VETO`): the original advancing cursor is suppressed if the current query's top picked token (Q15 weight at least 24,576, 3/4) differs from all token IDs proposed by the cursor. Otherwise the original cursor's causal and passage-contiguity rules apply.
2. **Unique prompt-source predecessor** (`R4_NCQ_UNIQUE_SOURCE`): the original cursor is allowed only if its preceding matched source entry and its successor belong to the already supplied prompt, and the matched predecessor token ID occurs **exactly once** in the prompt. It preserves causal age, passage continuity and cursor Q15 rescaling. This prevents some repeated-frame copied-token chains without knowing the answer span.
3. **Combination**: compose source uniqueness and live-query veto, with no other new parameter or threshold.

The fixed thresholds and uniqueness condition were selected after inspecting existing B/M/W cursor traces; they are **retrospective mechanistic hypotheses**, not prospectively established learned policies. No gradient, optimizer, checkpoint, runtime dense matrix multiplication, softmax, or transformer was added.

## Complete matched self-fed retained and novel population results

Each cell below is **exact facts / exact partner replies**, each out of 64. The original frozen model was assessed on the same splits.

| Split | Frozen original | Unconditional cursor | Query veto | Unique source | Unique + veto |
|---|---|---|---|---|---|
| Gate0c B | **59 / 64** | 57 / 43 | 57 / 60 | **57 / 64** | **57 / 64** |
| Gate0d P | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Gate0d M | 0 / **64** | **5 / 42** | **4 / 57** | **5 / 64** | **4 / 64** |
| Gate0d W | 0 / **64** | 0 / 43 | 0 / 60 | 0 / **64** | 0 / **64** |

All arms reached **128/128 natural EOS** in B, M and W. In P, the query-veto-only arm reached **127/128 EOS**; all other compared arms reached 128/128.

### Exact retained changes

- Unconditional cursor: M gains 5 full fact replies but loses 22 correct M partner replies, 21 Gate0c B partner replies and 3 established B fact replies (with one B failure repaired).
- Query veto alone: M gains **4** facts (docs 15, 28, 60, 61) but loses 7 partners; B loses three established fact replies and 4 partners; P loses one EOS completion.
- **Unique-source only**: M gains **5 complete novel-word facts** (docs 15, 28, 51, 60, 61) while retaining **64/64 M and W partners**. This is better retention than unconditional copying, but it **loses three original B fact successes** (docs 0, 1, 21) while gaining doc 48, leaving B 57/64.
- **Combined rule**: M gains **4** novel facts while retaining all M/W partners; B still loses the same three correct facts and gains doc 48. It therefore does not repair the critical Gate0c fact-retention failure.
- W complete multiword fact accuracy stays 0/64 in every arm. P remains a distinct response-frame generalization failure, not a value-copy acquisition success.

**Decision:** no tested rule simultaneously meets baseline Gate0c B `fact_hits >= 59` **without losing original successes**, partners at least 64/64, correct EOS, and a novel M/W complete-value gain. Neither the unique-source rule nor its combination is qualified for model promotion.

## Additional one-time Gate0e Q check

After the unique-source rule was specified using prior B/M/W evidence, the existing **Gate0e Q** split was evaluated once without further policy tuning. Frozen baseline and unique source both yielded 0/64 exact facts, 0/64 partner replies and 128/128 EOS. This shows **no independent transfer** to another prose population. The Q corpus was not used for parameter or rule selection in this NCQ-001P trial, but its pre-existing project history makes it inappropriate to claim a wholly never-inspected evaluation regime.

## Native verification

- `ncq_query_veto_rejects_disagreeing_source_and_preserves_weak_query_cursor` tests strong contradictory queries, weak disagreement, matching token, wrong fed token and BOS reset.
- `ncq_unique_prompt_cursor_rejects_repeated_and_nonprompt_tokens` tests no prompt boundary, unique source, repeated prompt token, generated-only repeat, missing source successor and hidden/reset source.
- `ncq_composed_unique_source_and_query_veto` tests both conditions jointly against contradictory and supporting queries.
- The original source cursor tests and previous negative controls remain active.
- Full native-vector test suite: **128/128 PASS**, zero failed.
- Release butterfly-v4 build: PASS. `git diff --check`: PASS.
- **Frozen B replay with `R4_NCQ_TRANSITION_TRACE=1` produced exact serialized conversation equality and original replay digest**, confirming instrumentation itself does not affect serving behavior.
- Original trained checkpoint SHA-256 remained unchanged; original `~/uor-r4` main checkout clean. Experimental source is uncommitted in the isolated checkout. No Wick GPU, production training or GitHub code merge occurred.

### Private evidence and integrity

Mac path `~/uor-r4-ncq-inputs/` contains `ncq001p-{veto,unique,combined}-{B,P,M,W}.{json,stdout,stderr}`, `ncq001p-trace2-{advance,veto}-M16.{json,stdout,stderr}`, `ncq001p-trace-B-baseline.{json,stdout,stderr}`, and `ncq001p-Q-{baseline,unique}.{json,stdout,stderr}`. Rust logs are `/tmp/ncq001p-native-tests.log`, `/tmp/ncq001p-unique-unit.log`, `/tmp/ncq001p-combined-unit.log`.

Evidence SHA-256:
- Unique B `9e4df3512a92c3bc64c03ef5d4a2bcb176f8bbf75159acee15aeb9cc14092166`
- Unique M `06e3cc5bb32da005184682e4cb6fd8dce10d64532cfb068e2f4a7ff6748d9f4b`
- Combined B `8e8148eb531741da00636425efd7f8661cd3b361dffe9da63688d880a4bee1e4`
- Combined M `e43fde7f9784f889bda1e0bdde6211752e4e51ce001c49ad0806179d2de5f811`
- Veto B `642fb6305cc75af1ea2c82b7be5904ac1166c3ffe2767988924e548a522fbd9c`
- Veto M `cd9f3450aa6404655a301c989900f5a59f5be74f99f130e88a6eaf2bf7ea8f72`
- Q baseline `f93f1a82b04f28255f98524b962452447920f150f66855aaa91703c27e3cd262`
- Q unique `7cee99d1be3bf0202b4d9ba53733f07107dd13b5812b0e725705cb552f1de4c6`
- Refined M16 unconditional trace stderr `972a7adb662a1eef664e035a67584fdfdf1855e28785b8460248c528da7cd444`
- Refined M16 query-veto trace stderr `6ba9ae95c674b929601bb851966b3765e5ac616eaf468fd3bdccf9a7da3c64e6`
- Read-only frozen B trace replay `86f7ef7515143d4f799dad4eea42a2426968af301e2ce794ee9af8e98998fdec`
- Isolated source diff including previous uncommitted NCQ diagnostics `09d80164b19ca6cfa9a5109ea1776a8a43a96818f63224221978bcb649ce2f5f`.

## Next registered scientific target: NCQ-001Q

**Stop heuristic sweeps on B/P/M/W.** The evidence demonstrates an observable causal conflict between maintained copy-origin identity and fresh-query source address, but fixed top-pick thresholds, simple source-token uniqueness and their composition cannot distinguish a valid unfinished source-value obligation from response-frame repetition without damaging existing results.

The next research milestone should define an explicit **learned or geometrically inferred, source-provenance-bound continuation state** with entry identity, causal transition and an independently scored obligation termination rule, rather than adding another test-tuned heuristic. Develop it as a separately reviewed native diagnostic with arithmetic invariants and no answer labels at inference. Use genuinely prospectively frozen training/validation/test word and prose populations, perform one bounded disposable native update, then require original fact/partner/EOS preservation plus improved novel-value generalization on a never-used test split before proposing any source change to `main`. Preserve all D84/D94 governance and GPU-first authority.

[executed on device: Caseys-MacBook-Pro.local (fb5bd4fc-de68-4f75-b674-a7b5a24eef94)]