# [codex] Independent persistent cursor fitness review

**FIT PASS** for the bounded ordinary integer serving comparison on Wick, conditional on the sealed fresh dispatch matching the captured prompts and independently decoded entry spans, and the independent stock replay passing for every reached row. This comparison tests entry, source continuation and native stopping on a frozen artifact. The supplied role, original prompt address and calibrated opener constrain the inference to those inputs. D85 train/serve qualification and the M2 reply bars remain separate evidence requirements.

The earlier work located 16 familiar bridge questions with promoted first error at offset 4 and the one-step change moving it to offset 5 along addresses 11, 12, 11. The new arms test whether supplied entry and/or retaining the emitted occurrence stops that reversion. Native EOS takes priority in the new arms, so exactness including EOS tests whether repaired copying also yields a complete reply. A native EOS during active continuation can still truncate the value. The one-step control and held-out home questions test source-specific effects and unintended changes. A first-turn cap excludes that row from second-turn measurements and remains in the attempted denominator.

The reviewer read the source and preflighted the modern writer against both historical panels on Wick. The frozen D11 checksum was `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The release checksum was `ae5a1c60d6f4413ff14cdfe9e681f44135efc4bbb3080ae4a2172e3fbfd7345a`. The three writer finite tests passed on Wick and cover standalone whitespace, repeated token IDs at distinct positions, missing/out-of-bounds and delimiter sources, gate mismatch, release, native EOS, and the historical one-step rule. The independent audit passed for all 64 reached historical rows, 48 of 112 primary attempts and 16 of 16 supplemental attempts. All 64 lexical, promoted and one-step replies, retry flags and retained raw words matched their earlier observations. The audit recovered the 16 primary matches and found none in the supplemental panel. Tampering with the stock proposal, initial cursor state or an action before the gate in a discarded pass each failed the audit. The historical replay is an instrument check on previously seen rows.

The audit verifies exact emitted token and source identities, the native next cursor, pass reset and terminal state, a separate proposal and actual cause after substitution, and source provenance even where a change preserves the same token ID. It verifies the unchanged native prefix against the promoted pass until actual divergence and records every EOS proposal or output event. The separator-inclusive source contains no supplied end, expected output or expected stopping position. In fresh scoring the decoded reference is confined to the independent grader. [Audit and replay instructions](../../../../labs/question-causal-state/persistent-audit/README.md)

Historical audit receipts are stored under `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-persistent-cursor/audit-preflight` on Wick. `capture.audit.json` SHA-256 is `a1319fa41c76aec31f1a9e98e6e9d2154459e5443f06661298abc4ddaeaba84b`. `supplemental.audit.json` SHA-256 is `43b89d0fca37649e60f028d79f6e97ec9623080f302c809b9748b878f651c6b1`.

## Sealed fresh replay

The final writer SHA-256 `7766491649581a3dd509552dfd0e5a51e482595d618a9fbf8f0d88534cdca48f` reproduced both historical audit receipts byte for byte. The audit passed on all 102 reached fresh rows from 160 attempts. The 58 reached job rows retried in each arm. All 44 reached home controls had one pass per arm and were identical across arms. The audit checked 510 retained passes and 290 discarded passes.

All 19 job cases matched by the independent one-step control moved from promoted addresses `[11,11,12]` to one-step addresses `[11,12,11]` at offsets 3–5. The promoted and entry arms first diverged from gold at offset 4 in those cases. One-step moved the first error to offset 5. Both persistent arms emitted from `[11,12,13]`, with first errors at offsets 8–15. Across all reached job rows, the first error moved later in 28 one-step, 11 entry, 20 continuation and 40 combined cases. None moved earlier, and none became exact through EOS. The same one home reply was exact in every arm.

The audit checked 237 EOS proposal events across retained and discarded passes. None changed on emission, and no intervention emitted EOS without a corresponding native proposal. No fresh EOS proposal occurred with the persistent cursor active, a case covered by the finite tests.

| Job arm | Retained native EOS | Discarded native EOS |
|---|---:|---:|
| Form promotion | 26 | 34 |
| One step | 12 | 34 |
| Entry | 25 | 31 |
| Continuation | 8 | 34 |
| Entry and continuation | 0 | 28 |

The fresh verifier rejected one altered retained EOS action, one impossible pre-gate cursor state in a discarded pass, and one false source address in a discarded native proposal. The unchanged row passed. In the same Wick directory, `fresh.audit.json` SHA-256 is `b4b06304237e24c9a78a6f642644813898ff53c9eaa226e5cb35bf5e2940847c`. `fresh.audit-counts.json` SHA-256 is `d10910dc6c0ae5e6ece772cbb3783f18a18e35170f544ac21b5bb58797c36628`.
