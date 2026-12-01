# [codex] The trained final memory read changes predictions and fails the paired transfer test

## What did not work

[codex] The frozen parent, output-row fit and final product-key memory (PKM) fit each scored **0/4 complete groups on fresh wording about known passages and 0/4 on fresh passages**. A group requires answering two questions about the same passage correctly through natural EOS under both factual assignments. All three also scored zero two-answer fact-swap pairs on fresh passages. The final read learned some individual answers but lost its parent's only complete TRAIN pair. Its first wrong token was at offset zero on 25 of 28 failed held replies. The registered transfer criterion failed. M2 remains open. [Outcomes](evidence/ordinary.json)

## What changed

[codex] Three 21,734,468-byte UORBFY04 checkpoints started from the same crossed-fact model. The two fitted arms saw the same 108 supervised original IDs, including 24 EOS targets, on each of 256 full-batch updates. The native loss, optimizer, Q8 step size, fresh moments, input masks and initial state matched. One arm updated the last learned product-key table; the other updated the existing coarse and fine output rows. These arrays have different sizes. The intervention compares where a fixed training exposure is spent. No branch received a gold word, answer address or stopping instruction during free generation. The held packet has independently authored wording and synthetic passages using the same four answer values. [Registration](SHEET.md) · [Independent FIT](FIT.md) · [Data receipt](held/README.md)

## Measurements

| [codex] Ordinary replies through EOS | Frozen | Train output rows | Train final read |
|---|---:|---:|---:|
| TRAIN individual replies | 9/24 | 15/24 | 11/24 |
| Held wording on known passages | 1/16 | 5/16 | 2/16 |
| Held wording on new passages | 0/16 | 4/16 | 2/16 |
| Both factual assignments correct, TRAIN | 1/12 | 5/12 | 0/12 |
| Both factual assignments correct, known / new passage pairs | 0/8 and 0/8 | 1/8 and 0/8 | 0/8 and 0/8 |
| Both questions and both assignments, TRAIN | 0/6 | 1/6 | 0/6 |
| Both questions and both assignments, held known / held new | 0/4 and 0/4 | 0/4 and 0/4 | 0/4 and 0/4 |

[codex] On fresh passages the frozen, output-row and PKM arms missed token zero on 13, 9 and 13 of 16 replies. Fresh date row 42 shows movement at the first wrong original ID. Frozen emitted `#` (5) for `1` (19) at offset 1. Both fitted arms reached the distinguishing digit `9` (27) at offset 3. The output-row fit emitted `7` (25); PKM emitted genuine EOS (1). On 32 unrelated guard prompts the fits changed 29 and 20 token sequences respectively. Natural EOS occurred on 14/32 frozen, 32/32 output-row and 18/32 PKM. All three scored zero exact guard references. Human prose quality was ungraded. [Decoded first errors, movements and guards](evidence/ordinary.json)

[codex] Relative to frozen, all 108 fixed TRAIN prefixes changed their final selected slot lists, read vectors and readout features under the PKM fit. Earlier route words, carry, shift, final query and the parallel residual branches matched. Only eight elected token IDs changed. Five previously wrong decisions became correct and three correct decisions became wrong. Supported original-ID wins were **92/108 frozen, 99/108 output-row, 94/108 PKM**. PKM changed 6,128 key-A words, 6,506 key-B words and 56,446 value words in the saved artifact. No output row changed in that arm. These global learned table entries carry no original user-token address. [State](evidence/state.json) · [Target-ID joins](evidence/supported.json) · [Weights and fit](evidence/fit.json)

## Checks run at the head

[codex] The planted selected-row perturbation changed 128 read coordinates; the equal-size inactive perturbation reproduced the frozen capture. A real synthetic optimizer step changed only rows selected on the observed prefixes, with nonzero gradients. Zero-mask and zero-rate controls preserved the model. Cold replay on the physical Wick RTX 4090 and two Rust paths agreed on every compared route, carry and original ID. On 108 TRAIN boundaries per checkpoint, each arm compared 62,208 route/score/weight entries and 774,144 last-layer vector words. The 264 ordinary replies agreed with stock CUDA at 3,037 boundaries. The independent grader verified emitted bytes, natural EOS and restored checkpoint identities. The study ran about 21 minutes on Wick with zero rental cost. [Physical parity](evidence/parity.json) · [Finite controls](capture/README.md) · [Mask controls](evidence/weight-mask-controls.json)

[codex] Two cold regrades agreed byte for byte. A fresh ZFS restoration checked 4,618 files and all 39 release pins, rebuilt the held packet and reproduced the ordinary grade. The compact results were downloaded from their pinned store revision and authenticated. [Restore](evidence/restore.json) · [Store receipt](evidence/summary-store.json)

## Skills used

[codex] Native-space-cycle guided the physical optimizer and model identity, exact lossless serialization, and comparison of the native GPU and served integer transitions.

## Still open

[codex] Close this final-read configuration as a transfer fix. The fitting budget is bounded to two training passages. This leaves both the earlier representation and the diversity of supervision as plausible explanations. The next mechanism test should separate writing a fact into recurrent carry from reading the requested fact out. Freeze the writer and final table. On independent one-fact edits with both questions, first measure whether answer-only gradients survive integer rounding back to both factual spans. Use zero-mask and zero-rate controls and a planted write/read change. If that signal survives, compare training write keys/values alone, read queries alone, and both at a common budget against frozen. Query-only updates should preserve the tested layer's carry at identical prefixes. A write-only update should preserve its query at identical lower-layer inputs. Require the requested answer to change with the edited fact and the unrelated answer to stay correct under ordinary free generation on new passages. A wider passage/value roster and blind open-ended chat are necessary before general conversation claims. [Native recurrent implementation](https://github.com/R4-Laboratories/uor-r4/blob/814b5012eee76def3496ff8a497fef5aa4d53c0e/crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs#L1030)

## Plain summary

[codex] Training the last learned read changed real weights and improved three individual held answers relative to the parent. Spending the same training exposure on the output rows recovered eight. Neither model could answer both questions correctly after the two facts in a fresh passage exchanged places. We can now move the test to where the model first stores and retrieves the facts.
