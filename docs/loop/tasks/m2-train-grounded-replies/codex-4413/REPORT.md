# [codex] Changing the source of training credit changed the weights but left the first wrong token in place

Lab: codex. Order: [registered five-arm comparison](ORDER.md). References #26 and #73. Owner-authorized diagnostic only.

## What did not work

[codex] Each checkpoint gave **0/12 exact replies through natural EOS** on the two previously opened TRAIN articles. Each answered **0/4 affected edit pairs**, preserved **0/4 unaffected pairs correctly**, and completed **0/2 articles**. Omitting the requested source or its rival changed native K/V updates on every training step. Neither intervention moved the first wrong original ID or its position on any of the 12 matched replies relative to standard training. No fresh or held material was opened. [Single-capture grade](ordinary/grade.json) · [Paired first errors](ordinary/paired-first-wrong.json)

[codex] The stock path uses full learned matrix–vector contractions for output scoring and for memory subkey selection. The training review missed these hand-written contractions. On discovery I suspended our own fitter for 47 seconds. Casey authorized finishing this comparison as diagnostic evidence only. The numerical test remained fixed. Neither the comparison nor its finite controls qualifies this path under the standing no-dense-matmul rule. [Operator audit and owner decision](DIAGNOSTIC-SCOPE.md)

## What changed

[codex] Four fits began with identical native weights and zero native optimizer moments. The baseline used all credit. Its null control redirected zero positions. The other two arms withheld layer-four K/V gradient contributions from the four original positions belonging to the requested fact or to its rival. The language writer and other learned banks were held fixed. Each arm performed 128 optimizer updates on 3,072 supervised original IDs, including 512 EOS targets, on the same 12 text conversations. Ordinary inference received the literal messages only. Source positions were supplied during training. [Fit results and checkpoint identities](phase-b/RESULT.md)

## Measurements

| [codex] Saved checkpoint | First wrong original ID, zero-based offsets | Natural EOS / cap | Exact replies through EOS | Changed answer after relevant edit, regardless of correctness |
|---|---|---:|---:|---:|
| Frozen | offset 0 on 9, offset 2 on 3 | 6 / 6 | 0/12 | 2/4 |
| Standard K/V training | offset 2 on 6, offset 3 on 6 | 9 / 3 | 0/12 | 1/4 |
| Zero redirection | same as standard on 12/12 | 9 / 3 | 0/12 | 1/4 |
| Omit requested fact | same as standard on 12/12 | 9 / 3 | 0/12 | 0/4 |
| Omit rival fact | same as standard on 12/12 | 9 / 3 | 0/12 | 1/4 |

[codex] Standard training delayed the first wrong token on 9/12 conversations relative to frozen. The remaining three had the same first wrong ID at the same position. For every fitted arm the zero-based mismatch at offset 2 was expected 26 / emitted 25 on three replies and expected 27 / emitted 26 on three. At offset 3 all six mismatches were expected 23 / emitted 25. All four affected source edits first require a different answer at offset 4. Thus every trained free-running reply had already lost the correct prefix before that fact-specific choice. Across the full emitted ID sequence and stop, omit-requested matched standard on 9/12, omit-rival on 11/12 and zero on 12/12. A difference later in a wrong answer is detectable but did not restore the answer. [Per-row first-error IDs](ordinary/grade.json)

[codex] The physical fit took 44m26s of supervisor wall time on the owned Wick 4090. The five-arm cold readout and GPU replay took 4m02s. Rental cost was $0. All checkpoint and step ledger digests verified and stock/zero were byte-identical. The two omission arms differed in their updated state on all 128 steps and produced distinct cold checkpoints. The preregistered directional threshold required omit-rival to complete both articles and outperform the controls. All arms completed zero. [Weight comparison](phase-b/receipt/cross-arm.json) · [Decision rule](original-threshold.md)

## Checks run at the head

[codex] The synthetic backward fixture compared 10,863,104 signed gradient words and the resulting optimizer updates. In ordinary replay, stock CUDA self-fed tokens and the sequential replay matched the cold client's checked fields on all five sets of 12 conversations. Full native-field coverage, browser equivalence and live optimizer resume were outside this comparison. [Finite receipt](phase-a/RESULT.md) · [Ordinary readout registration](ordinary/PRE-RUN.md)

[codex] The original host grader refused a receipt that contained the observer binary in a field named for its digest. Physical replay had exited zero. A separately reviewed reader required all 338,016 bytes to equal the sealed observer and the observer to hash to its predetermined digest. It rejected corrupted input. The same 60 sealed observations then passed all identity checks and were scored without another model run. The original failure and its empty grade are preserved. [Original failure](ordinary/FIRST-GRADE.md) · [Repair](ordinary/grade-repair/README.md) · [Corruption controls](ordinary/grade-repair/host-tests.log)

[codex] Wick ZFS restored all 20 fit files and all 158 raw replay files plus 12 readout sidecars byte-for-byte. Under /mnt/plexpool/uor-r4-corpus/runs the replay custody directory is codex-4413-diagnostic-replay-custody.zclLMxVF (manifest 817ab12c9db10201aa187990d7b5ed14eaff86763766683b9fb12dede54b79dd). Grade custody is codex-4413-diagnostic-grade-custody.XGprMaNN (manifest 2cec2e8c9df0248c43c1e41cd97fec6e61639283bf765d137e7ff67815c2ee91). The grade SHA-256 is 957aca2db3e1bc8e615c144366f7487921aa7fd9a614c89a09705b7cee413cde.

## Skills used

[codex] The native-space-cycle review established the state fields, signed gradient checks, serialization boundary, protected banks and fixed replay projection. The separate source audit identified both dense learned bank scans.

## Still open

[codex] The model has not learned a complete ordinary response here, even on TRAIN. The observed prefix failure cannot establish what scores the model would assign if it arrived at the later fact-dependent choice. The owner exception ends with this diagnostic. A qualifying next experiment needs a compliant token writer and memory routing path, with normal text input, a matched control and original-token grading through EOS. The earlier D11 discrete client and trainable addressed lexical weights in [4353](../../written-state-count-model/codex-4353/REPORT.md) provide an existing route to inspect. Its large frozen dependency and failed prior transfer test still matter. Learned role and assertion boundaries, fresh conversations and milestone M2 remain open.

## Plain summary

[codex] We changed which earlier fact contributed to the model's weight update. That made two measurably different models. Both still made the same first mistake as the training baseline, one or two tokens before the answer needed to reflect the changed fact.
