# [codex] Independent 4409 held panel

The held editor supplied two additional phrasings per requested slot in each known passage and two independently authored synthetic passages. Each synthetic passage covers two separately identified slots with two question forms per slot. The new settings are conservatory judging and museum cataloging. The contexts use the existing experiment's candidate values and match the approximate length of the known passages at 232 and 233 bytes. The editor wrote the two assignments by exchanging only the nominated value spans. Both assignments are coherent, and each fixed question identifies the same slot in both passages.

The sealed editor source contributed 16 new normalized questions. All 52 questions were distinct across 12 TRAIN questions, 24 previous held questions and 16 new held questions. All 32 held ordinary prefixes and 144 held conditional prefixes were distinct within their respective rosters. None of these original-ID requests matched any of the 356 distinct earlier original-ID requests in the sealed 4407 and 4408 ordinary, conditional and TRAIN tapes. The exact check compared token arrays after verifying the inputs' checksum manifests. Each held cohort has four groups of four replies, crossing both slots with both fact assignments.

The planted perfect control passed all six TRAIN groups and all four groups in each held cohort. Immediate EOS, opposite facts, fixed original facts and a question-blind lookup each passed zero four-reply groups. The question-blind lookup passed six TRAIN single-question pairs and four single-question pairs in each held cohort, so paired scoring alone missed the failure to select the requested slot. These checks used generated fixture traces and ran no model.

Private custody on Wick is under `/mnt/plexpool/uor-r4-corpus/runs/codex-4409-final-pkm.7IsK7QcU`. The editor source was sealed before assembly. Reassembly reproduced the complete packet, finite traces and grades byte for byte.

| Member | SHA-256 |
| --- | --- |
| `held-editor-v1/held.json` | `bb50f0fdaf4e44448af1c66f5757283fe04dd4ea37bb48383a71e4d79831c67e` |
| `held-eval-v1/members.sha256` | `8bd1c542f4e910e6ef74cefd1c2b1ffde11a05306567ebaebda721e15221f50b` |
| `held-eval-v1/projection.json` | `8e55d44a0d1e5e11c59607da9b82a07f6a1539a351d8a6337521fdf6531c9df5` |
| `held-eval-v1/truth.json` | `e9c97feded8edb3fb7bb1e4fc6b7b861aa765b6ec9432bebbe86894d41251e63` |
| `held-verification-v1/members.sha256` | `5782c3582ebd95ea4788eabb60cc6c390ee47656de309b70b5ec8fb9365b8bdb` |
| `held-verification-v1/novelty.json` | `d79c4ec268cd90dcfb2e50793c012a7e00a69eb0c317eb31ac9ff4c160829950` |
| `held-verification-v1/finite/receipt.json` | `5ef8a0641ed4d55cb952e66f29f218a4d21d04d38e77d709850a39a0b5f21282` |

Use the [4408 builder](../../codex-4408/panel/README.md) with the existing tokenizer, 4407 TRAIN editorial, 4408 sealed TRAIN packet, 4407 evaluation packet and 4407 held editorial. Supply the new `held-editor-v1/held.json` and its digest as the last two inputs before a new output path. The output has the existing 4408 evaluation schema, with 24 TRAIN fact prompts, 32 new held fact prompts, and 32 unchanged unrelated guards. The fitter uses only the separate 4408 crossed TRAIN packet. The held editor source, truth, and conditional target tapes remain in evaluation custody.

The additional overlap check in [verify-novelty.jq](verify-novelty.jq) reads the 4407 and 4408 sealed source and token tapes alongside the new evaluation packet. Run [check-controls.sh](check-controls.sh) with the 4408 source directory, compiled 4408 grader, new sealed evaluation packet and a new output path to reproduce the finite grading receipt.
