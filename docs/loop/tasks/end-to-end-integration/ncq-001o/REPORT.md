# NCQ-001O: Inference-observable source-provenance cursor gates

Status: **PASS_NATIVE_PROVENANCE_CONTROLS; PASS_STRICT_RETENTION; FAIL_NOVEL_VALUE_ACQUISITION; NO_MODEL_PROMOTION**.

Date: 2026-12-01. Owner ARM64 Mac native CPU development, isolated checkout `~/uor-r4-ncq-006b`, base code `e6b4cab2c3a079368466d0499a919d96900ea7fb`. This is a governed D84-style finite test, not D94 GPU qualification. Canonical repository is **`UOR-Foundation/uor-r4`**, not the R4-Laboratories mirror.

## Research question and frozen observations

The preceding NCQ-001N read-only native census established that the original frozen model selects the correct first source-value token 64/64 on Gate0d M and 64/64 on W, typically with full Q15 source-read mass, yet copies no complete novel source values. The existing claude-463 advancing cursor repaired five M values but severely damaged the original Gate0c B and second-turn partner controls. It could take over from a perfectly good current source read after advancing a non-source response-frame position.

NCQ-001O tested whether **using only inference-observable source-entry agreement and current sparse query mass**, not a known target token or answer span, could constrain the cursor without new learned parameters or dense operations.

### Immutable input identities

- Retained Gate0c checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`.
- Original tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.
- Gate0c A/B data SHA-256 `e294e630e655c69be32b6bf094255550651f25fbbdfde3e47abee20bec7f5e5d`.
- Gate0d P/M/W data SHA-256 `71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96`.
- Original Gate0c B serving replay: 59/64 exact facts, 64/64 partner replies, 128/128 natural EOS. Original checkpoint is byte-identical after all trials.

## Source-provenance rule

The isolated `butterfly_kvread.rs` diagnostic extends `kv_advance_cursor` with two explicit, optional gates. Both require (a) the current 64-dimensional geometric KV query's top positive sparse pick to identify the **same historical source entry** as one of the last advancing-copy votes, and (b) that pick's sparsemax Q15 mass exceed a fixed confidence threshold. If those conditions hold, use the existing `kv_advance_cursor` integer step along the source passage, including token-match, passage continuity, visibility and causal age checks; otherwise fall back to the current query's unadvanced picks.

- **Majority provenance:** top current pick mass at least 16,384/32,768.
- **Strict provenance:** top current pick mass at least 28,672/32,768 (7/8).

Neither rule uses a ground-truth expected reply, a marked answer span, an inference-time token oracle, external model, softmax, dense matrix multiplication, or additional trainable weights. Source-entry identity is derived from the native `KvMemory` address; provenance is narrower than matching any token ID. The two experimental mode flags, `provenance` and `provenance_strict`, are explicitly non-serialized members of `KvCopyGate`; decoding a standard UORBFY04 checkpoint resets both flags to false. The experimental runtime enables them only on an in-memory clone. Production inference is unchanged.

The **important mathematical limitation** is that same-entry source agreement and high query confidence are not sufficient to establish that a task's value continuation obligation is active. This is a conservative source-coherence heuristic, not a demonstrated geometric learning/acquisition policy or a proof of globally correct copy behavior.

### Four complete self-fed populations, matched in-memory counterfactuals

Every arm ran the complete 64-dialogue Gate0c B or Gate0d P/M/W split (two replies per dialogue), with unchanged trained weights and tokenizer. The four arms are (1) frozen original without advancing cursor, (2) existing unconditional advancing cursor, (3) majority provenance, and (4) strict provenance.

| Split | Native facts / partners | Unconditional advancing facts / partners | Majority provenance facts / partners | Strict provenance facts / partners | All arms natural EOS |
|---|---|---|---|---|---|
| Gate0c B | **59/64 · 64/64** | 57/64 · 43/64 | 57/64 · **64/64** | **59/64 · 64/64** | 128/128 |
| Gate0d P (novel prose) | 0/64 · 0/64 | 0/64 · 0/64 | 0/64 · 0/64 | 0/64 · 0/64 | 128/128 |
| Gate0d M (novel single words) | 0/64 · **64/64** | **5/64** · 42/64 | 0/64 · **64/64** | 0/64 · **64/64** | 128/128 |
| Gate0d W (novel multiword) | 0/64 · **64/64** | 0/64 · 43/64 | 0/64 · **64/64** | 0/64 · **64/64** | 128/128 |

### Causal controls and interpretation

- Both provenance gates eliminate the unconditional cursor's large partner-reply regression, restoring 64/64 on original Gate0c B and independent M/W.
- Majority provenance **still loses two correct original Gate0c facts** (docs 0 and 21). It is **not retention-safe**, despite recovering all partner replies.
- Strict provenance loses **no correct Gate0c facts** and retains all previously correct partner replies. On B and P, strict produces the **same serialized conversation objects and historical digest** as frozen original. On M, it changes three fact texts, and on W one, but does not create any exact fact success. Thus strict is not merely a global no-op, but it does **not** acquire correct multi-token values.
- No provenance arm repairs a novel M or W complete fact, and P remains a separate response-frame generalization failure.
- The earlier existing unconditional cursor's M 5/64 fact recoveries disappear under both conservative provenance rules. The useful copies and harmful frame copies cannot be separated by simple current-query entry agreement alone.
- The strict cursor's 7/8 threshold is an **exploratory negative-control threshold**, selected after the retained failure was observed; it is not prospectively optimized or independently validated. Do not promote or market it as a learned safe policy.

### Native arithmetic regression controls

Two diagnostic-only tests in `butterfly_kvread.rs` exercise both provenance gates against unrelated current source picks, insufficient query mass, correct same-entry source match, wrong fed token and BOS/reset memory. The existing advancing cursor tests remain. Full `cargo test --offline -p uor-r4-native-vector --lib` yielded **125/125 passed, zero failed**. `git diff --check` passed.

Original `~/uor-r4` checkout is clean, retained checkpoint hash unchanged; experimental changes remain uncommitted in the isolated development worktree. The isolated checkout's `origin` was repointed to `https://github.com/UOR-Foundation/uor-r4.git`; `r4labs` remains the old mirrored remote. No GPU workloads, user processes or serving checkpoints were changed.

### Evidence manifests

Private native data files under `~/uor-r4-ncq-inputs/`:

- Majority provenance replay: `ncq001o-{B,P,M,W}.json`; SHA-256 respectively:
  - B `121d29a2a1346a33bdc5f3fa91fd7666dde3a86a56d5951c1df4fda746d20509`
  - P `68fb16183700dacf941f58a9c3d60540e910922260ef4b7d849116323ed10037`
  - M `6651644306c05263f2d73bdb157c001728ba221251c8421b0c5aa1587412659f`
  - W `1ae0a4b6f724847f33e462b3f2502376ef1f20a5eb02c8a35629e9ff435c8186`
- Strict provenance replay: `ncq001o-strict-{B,P,M,W}.json`; SHA-256 respectively:
  - B `a580f463f3da2718ad13ca332305edfd81147380bd83808c52bd9062b1aa38cb`
  - P `68e183d396e6d0c6c406c55dc33fd98f58da01ff55392fffe3894f837668b83e`
  - M `2d7b43c8847107e1e4ab8cd0b36c36e0c447b89ed815eb5768ea545d2e0c13ee`
  - W `75f6347ac63e2cc412b4461bee752b59275ed9d4dacf8a6b982fceba1615da9d`
- Matched unmodified and unconditional replay JSONs: `ncq001n-{B,P,M,W}-baseline.json` and `ncq001n-advance-{B,P,M,W}.json`.
- Complete source diff hash including prior isolated NCQ diagnostics: `f7e0da7226bbd259f07f68b739dbcd3d3d8cfde268824e6132dab4b529044767`.
- Full unit test log: `/tmp/ncq001o-native-tests.log`.

## Next registered experiment: NCQ-001P

The evidence rejects the idea that a confidence threshold over **current source matching alone** can distinguish useful value continuation from harmful frame cursor chaining. A stronger next experiment should use **causal source provenance across successive emitted tokens** with explicit memory state and independently observable transition conditions, without ground-truth value boundaries, known target words, task-specific token hardcoding or a change to the geometric model's native addressing. Start with a read-only cursor transition census on frozen matched success/failure states, explicitly separating response frames, value spans and partner replies for *measurement only*. Then test minimal legal state/transition constraints in isolated native inference and verify whether the original Gate0c B 59/64, partner 64/64 and novel M/W gains can coexist on the complete self-fed panels. Hold out future evaluation tasks from policy selection; a retrospective B/P/M/W sweep is insufficient to claim generalization.

No promotion, merge of experimental source, or D94 GPU qualification is authorized by this result.

[executed on device: Caseys-MacBook-Pro.local (fb5bd4fc-de68-4f75-b674-a7b5a24eef94)]