# REPORT: end-to-end-integration, claude-462 (Gate 0d: `kv-ptr` retrained from `f0` on multi-token values and varied frames): **FAIL: M 0 → 17/64, W 2/64, P 4/64 and Q 1/64 copied, S 59 → 41/64; training spans are reproduced without the read, held-out spans are not continued**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0e/SHEET.md](gate0e/SHEET.md) (FIT, non-author review). Follows [claude-461](../claude-461/REPORT.md). Owner approval: "Yes, run Gate 0d" (2026-11-30T19:27:56Z).

## What did not work, first

- **[claude] The Wick verdict is FAIL; rules 2–6 all missed** ([`evidence/run1/verdict.json`](evidence/run1/verdict.json)). Only rule 7 (the ablated file at `nokv`'s level) held. The instrument checks (rule 1) all passed, so this is a model result, not an instrument one (L-007).

  | Rule | Bar | `kv-ptr` | `nokv` | Met |
  |---|---|---|---|---|
  | 2, M exact | ≥ 32 and ≥ `nokv` + 20 | 17 | 0 | no |
  | 3, W exact | same | 2 | 0 | no |
  | 4, P copied | ≥ 32 and ≥ `nokv` + 20 | 4 | 0 | no |
  | 5, Q copied | same | 1 | 0 | no |
  | 6, S exact | ≥ 48 | 41 | 0 | no |
  | 7, ablated ≤ `nokv` + 5 on M and Q | | ablated 0 and 0 | | yes |

- **Most predictions for `kv-ptr` missed low.** Only M exact (17, predicted 10–45) and Q exact (1, predicted 0–30) fell inside their ranges. S (41, predicted 45–62), W (2, predicted 5–35), P copied (4, predicted 20–55), P exact (4, predicted 5–40) and Q copied (1, predicted 10–45) are all below theirs.
- **[claude] Spans: the copy now runs on for a few pieces, then stops.** The claude-459 file stopped after the first piece ("pantoscope" → "… is p."). This file finishes 17 M values and stops part-way in 12 more ([`evidence/run1/kv-ptr-M-client-score.json`](evidence/run1/kv-ptr-M-client-score.json)):

  | Expected | Reply |
  |---|---|
  | The password for the shed is pantoscope. | The password for the shed is pantoscope. |
  | Milo named the boat pyridinium. | Milo named the boat pyridin. |
  | The sign says aeroyacht. | The sign says aeroy. |
  | Tomas called the cat crablike. | Tomas called the cat crab. |
  | The label reads luniform. | The label reads lunction. |

  W is the same, shorter: 17 of its 62 misses are a cut-off prefix of the expected reply ("offscour vigilante" → "off with correctly", "dedicate ochraceous" → "dededate").
- **[claude] Training spans are reproduced without the read; held-out spans are not continued.** On the first 512 training conversations (Pool A diagnostic; totals in [`evidence/run1/run1.log`](evidence/run1/run1.log), the join to value kinds in [`evidence/run1/poolA-by-kind.json`](evidence/run1/poolA-by-kind.json) from the committed `*-A-replies.json`):

  | Value kind | `kv-ptr` exact | `nokv` exact (no read at all) |
  |---|---|---|
  | single token | 141/172 | 54/172 |
  | multi-token word | 152/170 | 91/170 |
  | two words | 151/170 | 78/170 |

  `nokv` reproduces 78 of 170 two-word training values with no read, so in this configuration the head alone can produce whole training spans. `kv-ptr` reproduces 151/170 of those, but only 2/64 held-out two-word values. **[claude] Reading:** the pointer supplies the first piece or pieces; the head finishes spans it has stored. On an unseen span there is nothing stored to finish, and the read does not step on to the next passage token. In this configuration, training on spans did not teach the pointer to continue an unseen one. This is an observation of one recipe and one data mix, not a closed mechanism (§4.1).
- **[claude] New prose: the model answers with another passage's sentence.** P exact 4/64, Q 1/64. 25 of 64 P replies and 17 of 64 Q replies reuse a reply frame from the training prose:

  | Question's expected reply | Reply |
  |---|---|
  | The lane was called alexanders. | The network is called cotte. |
  | The cafe is named load. | The book listed her as noon. |
  | They called the dog lancet. | The blend is labelled the family. |
  | The village is called exserted. | The only road is a gravel track. |

  At the first differing step the read's mass on the value is 10,294/32,768 on P and 10,827 on Q, against 28,505 on M. The claude-459 file had 0 on P. The read now partly finds the value in new prose, but the head names the wrong frame first. P partners: 0/64 for every file, because P and Q have no trained partner frame.
- **[claude] Single-token copy regressed: S 59 → 41.** Misses include a wrong name ("Owen called the cat bounce" → "Iris called the cat bounce") and spans that run on ("The label reads still." → "The label reads still named red box."). 50/64 still contain the right value (`value_copied`).
- **Pool A fit is lower than Gate 0c's.** `kv-ptr` answered 444/512 training conversations, against 512/512 in claude-459. The same step budget now has longer targets (stride 132 against 95; 35,452 supervised tokens against 30,150).

## What changed

- **`gate0d-train-data`** ([`src/gate0d_train.rs`](../claude-457/butterfly-v4/src/gate0d_train.rs)) writes the training and Q data ([`gate0e/data.json`](gate0e/data.json), byte-identical on regeneration). It fails closed if a held-out word appears as a whole word anywhere in the training text, a training value is a held-out word, a training word is used twice, or a training prose frame equals a held-out one. One unit test: `has_word_matches_whole_words_only`.
- **Training prose** ([`gate0e/train-prose.json`](gate0e/train-prose.json)): 16 new passages, with the same names as Gate 0c.
- **Scripts:** [`gate0e/run.sh`](gate0e/run.sh) (train both arms, ablate, score five sets, verdict) and [`gate0e/score.sh`](gate0e/score.sh) (claude-461's client scorer with the data file made a parameter).
- **No operator, trainer or recipe change.** The recipe flags are claude-459's.

## Measurements

All on Wick's 4090, $0, no pod. `kv-ptr` sha `edd9c88e…e3bf`, `nokv` `0885199b…778d`, `kv-ptr-ablated` `2c3f0e41…1d14` (full hashes in [`evidence/run1/artifacts.sha256`](evidence/run1/artifacts.sha256)); `f0` `8b67ccef…a90f`, pinned.

| Set | File | Exact | Pairs | `value_copied` | Partner | Mean `g` fact / frame | Forced argmax | Forced mass (Q15) |
|---|---|---|---|---|---|---|---|---|
| S | `kv-ptr` | 41 | 17 | 50 | 64 | 18,853 / 16,680 | 53/64 | 28,027 |
| M | `kv-ptr` | 17 | 4 | 20 | 64 | 18,801 / 16,796 | 54/64 | 28,505 |
| W | `kv-ptr` | 2 | 0 | 2 | 64 | 18,823 / 16,765 | 53/64 | 28,627 |
| P | `kv-ptr` | 4 | 1 | 4 | 0 | 19,313 / 16,927 | 15/64 | 10,294 |
| Q | `kv-ptr` | 1 | 0 | 1 | 0 | 19,313 / 16,896 | 17/64 | 10,827 |
| all five | `nokv` | 0 | 0 | 0 | 64 (S, M, W), 0 (P, Q) | 0 / 0 | ≤ 1/64 | 0 |
| all five | `kv-ptr-ablated` | 0 | 0 | 0 | 64 (S, M, W), 0 (P, Q) | 0 / 0 | ≤ 2/64 | as `kv-ptr` |

- Before and after, against the claude-459 file (claude-461's numbers): M exact 0 → 17, W 0 → 2, P copied 3 → 4, P forced mass 0 → 10,294, S exact 59 → 41.
- **Training:** `kv-ptr` 4,228 s, final loss 8,429 (Q15); `nokv` 4,062 s, final loss 18,200. Equal batch order (`44e3bb66…1386`). Copy pointer `dim` 1,024, `b` 8,411.
- **[claude] Reading of `kv-ptr-ablated`:** its read lands on the value as `kv-ptr`'s does (forced mass the same), and with the gate at 0 it answers nothing. Everything `kv-ptr` answers above `nokv` comes through the pointer.
- Full table: [`evidence/run1/summary.json`](evidence/run1/summary.json); every reply, client and replay: `evidence/run1/*-replies.json`.

## Checks run at the head

- `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA) at `7867f33e3`: 22 passed.
- On Wick, the `--features cuda` build and `uor-chat` (`chat-client,butterfly-v4-client`) from `7867f33e3`; the scripts, both binaries and all inputs are hashed in [`evidence/run1/inputs.sha256`](evidence/run1/inputs.sha256).
- **`run.sh` gates, all passed:** the `f0` pin; equal batch orders; a copy pointer in `kv-ptr`; GPU 0 token, read and gate diffs on all 15 scored replays; every replay report has its metrics; client == replay in reply text and stop on every turn of all 15, and in counts; every set 64 turns; the ablated gate 0 on every set.
- **M1** ([`evidence/m1/m1-digest-check.json`](evidence/m1/m1-digest-check.json), both `equal: true`; `evidence/run1/verdict.json` keeps the `m1_digest: "pending"` that `run.sh` writes, since the M1 step runs after it): `gate0b-replay` built without CUDA on this laptop from `7867f33e3`, on the copied `kv-ptr` (sha checked). Digests equal Wick's on Q (`32af7f…608d`) and M (`9923a8…0c4`) ([`evidence/m1/m1-kv-ptr-digests.jsonl`](evidence/m1/m1-kv-ptr-digests.jsonl)).
- `gate0d-train-data` regenerates `data.json` byte-identically (two runs).

## Skills used

- `native-space-cycle`: the integer state, operator and file format are claude-459's. Training and serving use the same typed operators. The replay is bit-identical across the Wick CPU, CUDA and the M1, reads and gates included.
- **Pre-registration (§4.5):** one non-author FIT review, rated FIT, with its own leak check (320 held-out words against every training string: empty). Its three fixes were made before the run (the metric guard, rule 7's metric named, scripts and binaries hashed).
- **Rivals, as the sheet set them:**
  - **R1 (one token, then the frame):** neither falsified (the falsifier is M exact ≥ 32; M is 17) nor supported as the sheet wrote it (the support test needs first-token truncation; the replies now stop after several pieces, "pyridinium" → "pyridin"). Forced argmax is 54/64. **[claude] Reading, set after the run:** a weaker form of R1 fits, in which the copy continues a few pieces and only spans seen in training finish reliably.
  - **R2 (piece memory, not copy):** the sheet's falsifier (rules 2 and 7 both hold) is not met, because rule 2 missed. R2's predicted signature is absent on held-out sets: `nokv` 0 and ablated 0 everywhere, so the 17 M answers come through the pointer. On training values, in this configuration, the head alone does produce whole spans (`nokv` 78/170 two-word training values).
  - **R3 (copy needs a trained reply frame):** not falsified (the falsifier is P and Q copied ≥ 32). Its full signature also needs M to pass, which it did not. P 4 and Q 1 copied, with training-prose frames from other passages in the replies.
  - **R4 (mixing costs single-token copy):** supported. S 41 < 48.

## Still open

- **The sheet's §6 branches that apply:** "M fails with R1's signature" (in the weaker form read after the run, not as the sheet wrote it) and "P or Q fail" (R3), with S regressed. The first says the next step is a design unit, not a run: a read that steps on to the next passage position after a copied token. One next step is proposed to the owner in the PR, not run.
- **No variant was run.** More steps, a different mix or more prose frames would each be a new configuration; the abandon rule ends the unit here. A low score is a measurement of this configuration, not a closed mechanism (§4.1).
- **Under-fit.** Pool A 444/512 against Gate 0c's 512/512 means this budget did not fit the mixed data. It does not explain held-out W 2/64 against training two-word 151/170.
- **The panel instrument from claude-461** (the client refuses consecutive user turns) is unchanged.
- The D94 freeze stays. `local/c462` (the M1 copy of `kv-ptr` and the build) is deleted at close. All three checkpoints stay on Wick under `~/work/claude/c462/run1`.

## Plain summary

Gate 0c taught the model to copy one new word from a passage. claude-461 found it copies only the first piece of a longer word, and cannot find the word in new kinds of sentences. This run retrained the same model on longer words and new sentences to see whether that fixes both.

It helps a little and costs something. On longer words in familiar sentences it now gets 17 of 64 right, up from 0, and often copies a few pieces before stopping ("pyridinium" → "pyridin"). Two-word answers and new kinds of sentences stay near zero: in new prose it answers with a sentence borrowed from another training story. Its old single-word skill dropped from 59 to 41 of 64. The model can produce its training words even without the copy, but in this run it did not continue a copy of a new word, so the proposed next step is a change to how the copy moves along the passage, not more training.
