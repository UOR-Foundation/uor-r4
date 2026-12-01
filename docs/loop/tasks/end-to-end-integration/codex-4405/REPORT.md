# [codex] Changing the remembered fact changes generated text but does not select the supported year

## What did not work

[codex] Across eight fixed-question year edits, neither carry-only nor shift-only exchange made the model select both source years in a pair. Every one of the 160 generated sequences across the two checkpoints, two directions and five arms reached the 32-proposal cap. Zero matched either full reference through natural EOS. The intervention was measured successfully. It failed the answer-recovery condition. [Physical grades](evidence/grade.json)

## What changed

[codex] Reopened the exact two 4404 checkpoints and eight counterfactual passage pairs. Every pair has the same question and an identical suffix after its last differing input token. At that token count, copy six layers of recurrent carry, seven stored shift lags per layer, or both components from the opposite passage. A separate sham copies the equal state just before the edit, then consumes the recipient's own edited passage. Each direction generates from its actual user-prompt ending. Only the separate ranking probe supplies the 1–4 answer IDs shared by the two references. The two saved weights stayed frozen. Hybrid outputs are experimental interventions. [Blinded panel](panel/README.md) · [Device operator](device/README.md)

## Measurements

| [codex] Weights and exchanged state | Both directions move the target score difference toward the source, /8 pairs | Full-vocabulary winner changes, /16 conditional decisions | Self-fed reply changes, /16 replies | Both source answers exact, /8 pairs |
|---|---:|---:|---:|---:|
| Unbanded, carry | 2 | 0 | 4 | 0 |
| Unbanded, shift history | 2 | 0 | 0 | 0 |
| Unbanded, full | 3 | 0 | 4 | 0 |
| Banded, carry | 4 | 2 | 13 | 0 |
| Banded, shift history | 1 | 1 | 4 | 0 |
| Banded, full | 5 | 2 | 12 | 0 |

[codex] On the banded checkpoint, carry alone moved the relative margin toward the source year on 10/16 individual sides. On zero sides did it cross from a nonpositive source preference to a positive one. Two full-vocabulary winners changed. One more side elected the source token, which can happen when a third token's score falls. On 13/16 sides a token other than either candidate won. The unchanged pre-edit shams reproduced every recipient and all full exchanges reproduced the opposite passage at both checkpoints. [Grader definitions](grade/README.md)

[codex] For the banded model, at pair 1 on the original side, the first error under identity was position 2 (expected ID 20, emitted 12). With the opposite carry it became position 1 (expected 223, emitted 287). The reciprocal exchange moved position 1 back to position 2. All other carry first-error positions were unchanged. Shift alone moved none. On unbanded, token 2 remained the first error for every reply under every arm. Carry changed later text on four of those unbanded replies without improving that first error. [Paired first errors](evidence/movement.json)

## Checks run at the head

[codex] Two finite device tests and four grader tests passed. The driver checked the original stock CUDA decisions and complete persistent states at the intact opening and diagnostic boundary. The cold grader reproduced both earlier ordinary cohorts and the original conditional rank arrays. The independently built portable client reproduced all 665,600 integer output scores (64 coarse plus 4,096 fine per row), all 160 intervention states, all 5,120 self-fed proposals and their state fingerprints. The checks passed for all four reciprocal full/sham controls per pair. The run and cold checks together took 35 seconds on Wick and used zero rental. The compact private ZFS archive was extracted and all 35 files verified. The public aggregate includes the 160 rows across both arms, with no raw prompt or generated text. [Parity](evidence/parity.json) · [Restore](evidence/restore.json) · [Fitness review](FIT.md)

## Skills used

[codex] Native-space-cycle guided the typed Q15 operator, original-ID vocabulary, fixed-point state injection, physical capture and cold portable replay. The run changes no production operator or default.

## Still open

[codex] These eight opened pairs across four article components are sufficient to show that changing just the banded carry can change what this writer actually generates. They do not establish general language understanding. The two-state intervention warrants moving on from retention-only work: the writer's preference seldom tracks the supported year and usually loses to a third token. The current pilots' two-level training loss is a rescaled square objective at each correct prefix. A fit can lower it even when serving still elects another cell or token. Prior whole-answer training cut this loss by more than half and missed every fit pair. [Whole-answer study](../codex-4398/REPORT.md)

[codex] Train the shipped output weights as a positive control on one or two genuine, paired TRAIN passages with both questions and complete different answers. First check for identical frozen feature vectors with conflicting targets. Hold recurrent layers and projections frozen. Train the existing shared coarse centroids and fine original-token readout rows against the strongest eligible rival at each answer position, including EOS. Measure both coarse and fine native margins after quantization; reject updates that round to no change. Compare true assignment, exchanged assignment and frozen controls at equal exposure. The fit must generate both full answers in the ordinary client from the actual prompts. Score fresh paraphrases and passages separately after freezing. Failure on the tiny fit calls for distinguishing integer update, objective and frozen-feature limits before increasing training size.

## Plain summary

[codex] Transplanting the memory of the other year changed the banded model's reply on 13 of 16 sides when we moved carry alone. It still never produced the two corresponding complete answers. This locates a real influence on generation. The next test is whether training the ordinary output weights can convert that influence into correct words.
