# NCQ-001Q: Native geometric continuation-state learning and multi-token exposure audit

**Status: PASS_NATIVE_EXPOSURE_AUDIT; PASS_INTEGER_ROUTE_FINITE_TEST; PASS_ONE_COLD_NATIVE_UPDATE; RETAINED_GATE0C_GAIN_ONLY; FAIL_NOVEL_VALUE_TRANSFER; FAIL_ROUTE_STABILITY; NO_PROMOTION.**

Executed 2026-12-01 on the owner's ARM64 Mac using Remote Desktop Commander. Source base in isolated `~/uor-r4-ncq-006b`: `e6b4cab2c3a079368466d0499a919d96900ea7fb`. Canonical GitHub origin: **UOR-Foundation/uor-r4**.

## Question and lawful scope

NCQ-001N/P established that the frozen model can initially locate a source value, but its native copy cursor can lose source identity or copy the response frame, especially during novel multi-token values. NCQ-001Q asked whether a *learned, source-address-bound continuation obligation* is even supervised by the registered Gate0c data, and whether correcting that exposure yields measurable acquisition without breaking the native state/geometry constraints.

This is an **owner-authorized D84 CPU development diagnostic**, not D94 GPU qualification. It uses only integer features, signed fixed-point routing dots, a bounded integer perceptron and the existing native integer model/backward/AdamW. It introduces no float master, dense matmul/GEMM, softmax/squashing, foreign neural teacher, inference-time ground-truth oracle, or new production serving format. The tiny learned routing readout is **not wired into native decoding or promoted**; its classification numbers are diagnostic. All full-model updates are one **in-memory disposable** cold optimizer step and are never saved or substituted for the original checkpoint.

### Immutable input seals

| Source | SHA-256 |
|---|---|
| Retained Gate0c checkpoint `kv-ptr.uorbfy04` | `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` |
| Original ByteBPE tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Gate0c A/B data | `e294e630e655c69be32b6bf094255550651f25fbbdfde3e47abee20bec7f5e5d` |
| Gate0d P/M/W data | `71c43cef32dfa01ff2f53e186d551d3e7514f49e4c9cba726ae9405abdbe8d96` |

## Finding 1: the training programme contains no multi-token source-value examples

A new **native ByteBPE source/reply span census** enumerated *every* registered Gate0c Pool A conversation, not merely a sample. `value_tokens` finds the actual reply-value span and source-value span with the native tokenizer, with the expected source value used only in the offline census.

| Population | Source/reply values requiring 2+ tokens | Supervised continuation positions after the first value token |
|---|---:|---:|
| Gate0c Pool A, **1,652 training replies** | **0/1,652** | **0** |
| Gate0c Pool B, 64 held-out familiar replies | 0/64 | 0 |
| Gate0d M, 64 novel single-word replies | **64/64** | **174** |
| Gate0d W, 64 multiword replies | **64/64** | **412** |

Both source and reply spans have exactly one ByteBPE token in **all 1,652 A** and **all 64 B** examples. M has reply-value token-count histogram `[0,0,8,22,20,10,2,2]` over bins 0,1,2,3,4,5,6,7+. W has `[0,0,0,0,2,5,9,48]` over the same bins. This is a **measured mismatch in the registered fine-tuning/evaluation task**, not a claim that the entire historical model has never encountered multi-token text.

The retained frozen model's apparent ability to start a source copy has therefore never been directly supervised *within this Pool A task* to maintain the copied value beyond one token. The finding explains the absence of continuation examples but does not prove sufficiency of adding them.

## Finding 2: lawful synthetic Pool A exposure supplies continuation labels

A separately gated Rust module `ncq001q.rs` builds composite values **only from pre-existing Pool A values**: alternating fused pseudo-words and two-word phrases. It changes the matching source passage and supervised fact reply identically, leaving partner question/answer labels unchanged. No target word or multiword phrase from Gate0d M/W is introduced into training.

Predetermined diagnostic split from original Pool A: records `i % 16 == 0` for the 104-document train set, `i % 16 == 1` for the 104-document internal validation. Composite salt is 7 for training and 11 for validation. Their **exact composite value overlap is zero**; composite training also has **zero exact value overlap with M and W**.

| Synthetic population | Values with 2+ tokens | Positive continuation positions |
|---|---:|---:|
| 104 composite training examples | 104/104 | **182** |
| 104 composite internal validation examples | 104/104 | **175** |

This is deterministic in-session augmentation, not a new tokenizer vocabulary or a lossless state rewrite.

## Finding 3: an explicit learned integer continuation readout is unstable

The diagnostic-only `IntegerObligation` is a nine-coordinate signed integer routing readout. Inputs are native **inference-observable** sparse query weight, source-entry address/prompt provenance, current native prediction agreement, prior token/source offset continuity, copy-gate Q15 mass, source-token uniqueness and relative address. No expected next-token ID, ground-truth source-value start or named answer word is a feature. A sign-error integer perceptron update learns the routing coefficients from teacher-forced Pool A labels. A separate `ObligationState` holds entry identity, active flag and causal age, with a native arithmetic test for contiguous source transitions and reset. **The readout only predicts an obligation label in research diagnostics; it does not control the actual model's generated tokens.**

With the original 104 single-token Pool A examples, there are **0 positive training labels in 1,092 next-token positions**; both deterministic training orders learn to reject every continuation. Against Gate0d M that means **0 true positives and 174 false negatives**.

With 104 *composite* Pool A examples, there are **182 positive labels in 1,274 next-token positions**. At a single declared integer mistake-update rule, order matters sharply:

| Deterministic training order | Composite validation TP / 175 | Composite validation FP | M heldout TP / 174 | M heldout FP | W heldout TP / 412 | W heldout FP |
|---|---:|---:|---:|---:|---:|---:|
| Ascending | **0** | 0 | **0** | 0 | **0** | 0 |
| Reversed | **50** | **187** | **28** | **98** | **67** | **90** |

Reversed-order readout additionally produces 182 false positives on the all-negative original Pool A validation (1,092 positions) and 86 false positives on the original all-negative Gate0c B panel (468 positions). M has just one inferred consecutive-source state transition in this arm; W has zero. Thus a genuine, nonzero trained signal exists, but **it does not satisfy stability, precision or inference-time causal-continuation qualification**. No threshold was tuned on M/W, and no trained classifier was silently installed in the model.

## Finding 4: actual full-model native update repairs a familiar suffix, but does not transfer

A second **independent, full-model** experiment used the existing native `ButterflyV4Model::accumulate_sequence_grad` and `apply_adamw_step`. Both arms start with the same retained checkpoint, fresh zeroed native optimizer moments, original deterministic 16-document selection across Pool A, Q8 learning rate **2048**, WD shift 20, epsilon 16, sparse skip and PKM keys enabled, fixed optimizer seed **20261130**. Only the supervised training text differs: original single-token Pool A facts versus 16 values composed from those **same 16 training-only originals**.

- Original single-token update: 292 supervised positions, preupdate accumulated native loss **621,662**. Disposable model hash `1b56787a35a8845bade932e6cd8e1c2f00872bd3aae2c5029e6ec6d21d737d26`.
- Synthetic multi-token update: 318 supervised positions, preupdate loss **44,806,155**. Disposable model hash `fcb37ae071fa6368f44e01c2d364881170d117e36f105d72c81f0d74db83e65b`. These different preupdate losses are **not directly comparable**, because the supervised documents differ.
- The synthetic updated model remains in memory only; the saved checkpoint hash stays unchanged.

| Original self-fed evaluation | Frozen model | One original Pool A update | One composite Pool A update |
|---|---:|---:|---:|
| Gate0c B exact facts /64 | **59** | **58** | **60** |
| Gate0c B partner replies /64 | 64 | 64 | 64 |
| Gate0c B natural EOS /128 | 128 | 128 | 128 |
| Gate0d M exact facts /64 | 0 | **0** | **0** |
| Gate0d W exact facts /64 | 0 | **0** | **0** |
| Gate0d M/W partners /64 each | 64 | 64 | 64 |

The composite-trained model **recovers Gate0c doc 17 (`safely correctly.`) without losing any original Gate0c B successes**. By contrast, the matched original-update arm loses previously correct doc 0 (`powder`) and repairs none. This is a **bounded, specific measured gain**, not evidence that the new multi-token learning signal uniquely caused it; the gradient and optimizer update affected many shared parameters and the B outcomes have been repeatedly inspected in earlier NCQ work.

**No novel M or W fact was repaired.** The new training exposure is necessary to study the failure but has not solved held-out value copying under one cold update.

### Newly composed held-out source-value combinations

An additional evaluation uses **104 rows (52 intact original/edit pairs) from Pool A**, selected deterministically by `i % 32 == 2 || i % 32 == 3`, and composes their source and reply values with salt 11. These combinations are **not among the 16 composed training values** (exact overlap 0); the generated rows have SHA-256 `76cc5434c05aa64f6849d3de03a9804abf78cc6123cf71737173d4bf0123c75f` and are not published as a corpus. They share familiar Pool A templates and constituent words, so they are an **internal compositional validation**, not an independent novel-domain transfer test.

| Self-fed composite validation | Exact facts /104 | Partners /104 | Natural EOS /208 |
|---|---:|---:|---:|
| Frozen model | 0 | 104 | 208 |
| Original 16-doc update | 0 | 104 | 208 |
| Composite 16-doc update | **0** | 104 | 208 |

This rejects a broad multi-token acquisition claim even on familiar templates recombined with unseen complete source values.

### Actual train/serve parity

On the composite-updated *in-memory* checkpoint, `ButterflyV4Model::step` versus `ButterflyV4Prepared::step_greedy` agreed on **444 processing steps** across Gate0c docs 0,17,49 and both turns, including each emitted token and complete coarse/fine score arrays. A repeated model update with parity instrumentation produced the exact same replay digest and all 64 serialized conversations as the first composite-updated B run. This is a **registered subset parity check**, not entire-panel/GPU parity.

## Preservation, tests and evidence

- Native Cargo release build PASS.
- The separately gated integer state and composite-data invariant Rust unit tests: **2/2 PASS**.
- Full `cargo test --offline -p uor-r4-native-vector --lib`: **128/128 PASS**.
- `git diff --check`: PASS. Original source checkpoint SHA-256 unchanged. Original `~/uor-r4` `main` checkout clean.
- All experimental source, including `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/ncq001q.rs`, remains *uncommitted in the isolated development checkout*. Only this evidence report is submitted for GitHub review/merge; no trained candidate, augmentation corpus or production source is promoted.
- The experiment uses CPU development authority, and has **NOT** passed the D94 GPU authority bar. Do not market as general language capability.

Selected private Mac evidence under `~/uor-r4-ncq-inputs`, SHA-256:
- `ncq001q-composite-M.stderr`: `d451e07330bd1545d91b53ac1d9d9a1b623fc1aec6ef52171926d26bcbc30d5e`
- `ncq001q-composite-W.stderr`: `d72c49a83e982e9db3ec4835e98c3b6af94faccc84b12aeb6e00696e628daf75`
- `ncq001q-native-composite-B.json`: `0403fe03f33b6a3e22afdd48c4d4f6b0c5abb67d230d92f31d6e081d15c6fb39`
- `ncq001q-native-composite-M.json`: `30fcdb03e24c26363c044c901c435d572039b7711877fcd48769f0078fab7c6f`
- `ncq001q-native-composite-W.json`: `d09f9544dd73b2a808a6817628c79a1742871a3cb64e3db66d5863006a76d9bf`
- `ncq001q-native-control-M.json`: `1e1d73c3605c7de8c04a1c52a12cc3ccf241abddfb61e72a86a76ca9f8ab08cb`
- `ncq001q-native-control-W.json`: `92118e0d12e96aa998c3ca279162b8faab447a85f9edc12f375665582617645f`
- `ncq001q-heldout-{frozen,original,composite}.json`: SHA-256 respectively `1fe2b8cbfbae5c276849e932b9701dd6a2c99d7f9f0ba21b8f1a521bbba2e1b5`, `15ff1c38a583d7a014d91e538eae6ea27acacb6c0387ace3c7f4fa516c31cf7f`, `2905d34202f60573cef576530ef6c3a132df96ee7259d58a20f1fd45ced59f4d`.
- Parity evidence `ncq001q-composite-parity-B.stderr`: `b1de324e947e7c3e20c982f2dd03f59b705be5b30a17e1ab83962d641f70b2dd`.
- Isolated source diff (tracked files) `ed1a1b0169202e0b203134cdb1f2559c7681b9b4fdc93497d4c9e4b816f1222b`; new separately gated experimental module `ncq001q.rs` SHA-256 `eebde86b4e65cc91712cbb936815adc215c6900a60b9dfbb311aa39efb43286d`.
- Logs: `/tmp/ncq001q-final-unit.log`, `/tmp/ncq001q-native-tests.log`; native compile and replay logs remain beside the data above.

## Decision and NCQ-001R follow-up

**NCQ-001Q successfully identifies a *hard supervision-distribution mismatch* and performs the first bounded lawful training exposure correction. It does not deliver a qualified source-continuation language mechanism.** The original A training corpus gives no multi-token source-value continuation labels whatsoever, while M/W require hundreds. Synthetic exposure makes those labels available and can repair one familiar suffix with a full native update, but 0/104 compositional validation and 0/64 M, 0/64 W show no transferable acquired copying. The small independent routing learner is order-unstable and not safe to serve.

**NCQ-001R should register a genuinely prospective multi-token training/validation/test generation protocol with ≥200 fresh scored rows and two seeds, exceeding Charter §4.3's minimum-power conditions, audit the source and reply ByteBPE span distribution *before training*, and train a causal **source-address-plus-continue/terminate state** with a native integer loss on explicit positive/negative obligations.** Its training must distinguish response frame, source word onset, interior subword, end-of-value, and partner/EOS controls, and the learned state must be shared by training and native serving; no inference-time answer token or hardcoded response template. Only after finite CPU exact route/carry/copy parity and prospective held-out recall/precision pass should D94 GPU qualification and full self-fed retention be attempted. No more retrospective threshold sweeps over B/M/W.

No experimental source promotion, freeze exception, checkpoint overwrite, rented GPU, or production architecture change is authorized by this result.

[executed on device: Caseys-MacBook-Pro.local (fb5bd4fc-de68-4f75-b674-a7b5a24eef94)]