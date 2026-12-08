# AR-014 ORDER | Original next-BPE coarse readout credit and copy-gate coupling

**Preregistered 2026-12-04, before writing or running the experiment.** Branch `ncq/ar014-native-coarse-copy-credit-20261204` stacked on completed AR-013 `6565de832` (draft PR #4474). Canonical `main`, all other labs, frozen checkpoint and original tokenizer must stay unchanged. Original frozen UORBFY04 SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original ByteBPE SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Reserved S21 TEST sealed. Reuse shared S59 Rust build cache on Mac with low disk; no other agent deletions.

## Exact question and training boundary

AR-013 independently showed the **correct target coarse cell never wins** in 96 native frozen actor-frame traces, including 21 where the correct source genuinely votes. This does **not** mean copy gate is dead (47 actual greedies changed) or that coarse output alone solves 75 upstream non-voted cases.

Use only historically exposed S59 TRAIN article0,2,3 crossed actor/source order/value questions (**24** last-BPE training targets). Strict gradient-unseen actors1,4,5 (**24**) and extra article6 (**8**) are not touched during optimizer updates; these were historically exposed elsewhere and are NOT fresh-blind. Ordinary4 and ordinary16 original S44/S59 sentences are independent preservation controls; sealed S21 TEST is not opened.

From byte-identical frozen original model, compare one-step **original native next-BPE masked** gradient updates with fresh independent AdamW moment states, no gold source-address gradients, no special-casing actor/name/source IDs, no manual target coarse-cell forcing. **Exactly one update** per candidate arm, `lr_q8=512`, `wd_shift=20`, `eps=16`, `seed=9`, training gradient divided by original 24 rows toward zero (checked signed integer arithmetic). Arms:

1. **Sham:** original frozen checkpoint, zero updates.
2. **Coarse-only:** original `g_coarse_centroids` (64×dim) from *actual native coarse+fine next-BPE loss with mixed copy votes*, all other gradient fields zero, exactly one existing original `apply_adamw_step`. This produces real next-BPE-derived coarse movement, not target-cell annotation by the harness.
3. **Copy-gate-only:** original native `g_kv.copy_w` and `g_kv.copy_b` from identical target loss; other gradients zero, exactly one existing `apply_adamw_step`. Copy gate may be missing/zero/closed: verify and report. This isolates gate credit from learning source addresses.

Do **not** mix source-WQ/WK or fine head in these arms, and do not change source scoring, tokenizer, copy-vote composition, coarse/fine inference rules or model checkpoint. If existing optimizer applies weight decay to zero-gradient parameters, prove unwanted parameter movement is **zero**, or abort as instrumentation and implement a specifically bounded research-only original AdamW slice update instead. A qualified mechanism claim requires original coarse and copy features to move, be source/target-free at serving, and demonstrate actual native greedy correct token, not merely a gradient.

## Measurements

Before/after original 24 TRAIN, 24 strict gradient-unseen and 8 extra, replay each prompt with native reference-versus-prepared exact per-token parity, locate physical writer source keys via real `entry_step`, and use read-only original AR013 `research_native_copy_output_trace` on identical no-frame final token. Count true actor-associated **sparse source positive**, correct source Q15 gated copy votes, actual coarse-cell winner versus target coarse, actual generated next-BPE correct first/second fact, correct reciprocal pairs, native copied-token coarse margin and target-word / correct-source vote correlation. Check whether gate changes source effect or coarse centroids influence all phrase output. Target BPE is used **only in genuine next-token gradient during training** and offline grading at evaluation.

Original ordinary4 + 12 additional snippets (ordinary16) must not degrade for promotion; compare native next-BPE loss and generated last BPE under unchanged controls. Detect long-running compute, disk pressure and conflicts. No blind qualification or GPU claims.

**Stop rule:** If the original gradient shape lacks a lawful gate signal or zero-gradient decay changes non-target weights, mark instrument negative. If both isolated arms fail correct generated next-BPE and ordinary preservation, stop optimizer sweeps and proceed to a formal joint relation-to-coarse credit architecture synthesis, not arbitrary coarse-margin patches. No gold source-address/target-cell lookup at inference. Do not merge directly into protected main.

**Deliver:** Original frozen native experimental evidence, independent saved-only Rust parameter-difference and generated-token receipt audit, explicit negative-first report, notebook, PICKUP, exact source hashes, two harness tests, 139 library tests, native no-research build, draft stacked PR and request genuinely independent review. Correct source and correct generated token must be distinguished.
