# Native fixed-passage question-to-source read

## What did not work

[codex] **Negative on the registered source-choice gate.** The aligned, exchanged and frozen heads each solved **0/371** fixed-passage question pairs on TRAIN. Aligned recovered four individual original source starts, exchanged three and frozen one, out of 287. Each arm also returned the right first token ID once from a wrong address. No arm solved any of the 41 unscheduled questions, nor either assignment jointly on any of the nine same-opening-ID pairs. The article reserve remains sealed. We did not run the writer, generate a reply or grade EOS on these 287 questions. [Original-address scores](evidence/source-starts.json) · [Matched and unscheduled strata](evidence/train-strata.json)

## What changed

[codex] The fixed-passage SQuAD TRAIN projection froze all 1,062 original questions from 130 previously studied paragraphs and 25 article components before opening fit labels. The fit portion contains 2,818 distinct-text pairs. Of these, 371 pass the two-positive distinct-original-start test, including nine whose opening token ID is identical. They use 287 unique questions in 86 paragraphs. The matched schedule trains on 123 disjoint pairs and leaves 41 of the 287 questions outside its update schedule. The seven reserved article components contain 304 questions and 1,145 ungraded pairs. Two independent deterministic intakes reproduced all freeze and grade bytes. Five intake tests and three corruption probes passed. [Fit grade](evidence/intake-grade.json) · [Schedule and input identities](evidence/fit-workload.json)

## Measurements

[codex] The model responded to the question and the fit changed real weights. All 371 question swaps changed the raw 512-word query carry. Across 492 opportunities per trained head, the native update accepted 485 aligned and 484 exchanged. The aligned head changed 197/287 cold picks relative to frozen, recovering four correct starts and losing the formerly correct one. The exchanged head changed 198/287, recovering three and losing one. Both fitted heads selected some token in the passage on 263/287 questions versus 243/287 frozen. That shared gain does not identify question-to-answer learning. All three 12,297-byte heads reloaded losslessly, the physical multiwindow test passed, and all 861 cold picks and output words matched portable replay. [Update log aggregate](evidence/updates.json) · [Question-state and pick changes](evidence/diagnosis.json)

[codex] The two matched fits took 5.02 seconds together including portable differential checks. The three cold score sweeps took 1.52, 1.51 and 1.52 seconds for frozen, aligned and exchanged. The second rental returned its full manifest to Wick ZFS and closed at 96 metered seconds, $0.869/hour. Total estimated GPU rental for capture and fit was $0.0927, excluding any provider adjustment. [Run times and update calls](evidence/fit-timing.json)

[codex] The physical CUDA checkpoint capture and cold portable process produced byte-identical state files for all 287 questions, covering 37,624 original candidates and 287 assistant-marker queries. The CUDA process took 63.09 seconds and the portable process 123.22 seconds on the same rented server. Their common state SHA-256 starts 8d9fca4e4efb. After checksum readback on Wick ZFS, the rental closed at 288 metered seconds and $0.869/hour (estimated compute $0.0695). This qualifies the frozen state input for the independent fit review. [Both backend receipts and timing](evidence/capture.json)

## Checks run at the head

[codex] The independent fit reviewers matched the Wick binaries to their source overlays, tested the original-address grader with planted same-ID substitutions, and checked the compiled SM89 instructions. The physical multiwindow fixture passed. Cold CUDA and portable outputs agreed through each actual update and each subsequently scored read. The private packet was force-downloaded at its pinned revision and all 52 members passed readback. [Physical read build and tests](evidence/read-build.json) · [Custody and replay](RESTORE.md)

## Skills used

[codex] The native-space-cycle contract governed exact lossless serialization, original-coordinate identity, and portable/physical replay for each update and inference. [Contract](../../../../../.agents/skills/native-space-cycle/SKILL.md)

## Still open

[codex] The next discriminating measurement is the rank of the two valid answer starts against each other at a fixed passage, followed by their ranks against all original candidates. Use the same frozen artifacts. A query that ranks its own start above its partner but still misses globally points to competition from other occurrences. Failure even between those two addresses points upstream to the query/key representation or its training credit. Register that TRAIN diagnostic before execution. A supplied two-site comparison cannot qualify ordinary serving.

## Plain summary

[codex] Changing the human question changed the model state. The native reader learned different weights but could not answer both questions about the same passage at their original addresses. No additional training dose or reserve evaluation was selected from this result.

## Repository cutover

[codex] The move PR merged on 28 November at 17:18:54 UTC as 4fd2210acd7d. In this worktree, git remote listed R4-Laboratories/uor-r4 for origin fetch and push, UOR-Foundation/uor-r4 for legacy fetch, and DISABLED-old-org-hidden-2026-11-28 for legacy push. The coordination mirror has the same remotes. The earlier migration receipt covers the active Wick playground checkouts. The rental receives an exact input bundle and has no project clone to repoint. The gh default printed R4-Laboratories/uor-r4, and gh repo view returned the same nameWithOwner. [Move PR](https://github.com/R4-Laboratories/uor-r4/pull/1)

[codex] The laptop has no ~/.config/uor-pod override. The config scan returned no old-org match in ~/.config/uor-r4. The earlier audit recorded the paused old-issue watch and historical evidence links. After fetch, merging current origin/main (0bc8c7471209b51cb41c3e5c5d3f3635733026f0) printed “Already up to date.” The locked release harness rebuilt from that main and was installed by atomic rename. Its SHA-256 is d74fea95bdcf2771fb49643ef76588d1127e4e19d4195c039a2480d2a85150d6. The refreshed status reported M1 complete at 6/6 and M2 in progress with DEV 512/512, target 256/512. Its M2 entry still requires a genuinely fresh panel and clean D11 export on one model.

[codex] Old PRs 4367, 4369, 4370 and 4371 were re-reviewed and merged as new PRs 2, 3, 5 and 6. The separate scope decision and source-release unit merged as PRs 4 and 8. Old 4139 is preserved as draft 7 with a fresh CHANGES record on 76d65cef1. That PR still targets claude/corpus-trainer-443. This unit is draft 22. Reading the replacement loop issue 2028 returned HTTP 404; coordination stays in the REPORT and local bench. Claude's subsequent PR 18 updated xtask and the Studio frame host. This unit makes no deployment or owner-receipt change. [Draft 7](https://github.com/R4-Laboratories/uor-r4/pull/7) · [PR 18](https://github.com/R4-Laboratories/uor-r4/pull/18) · [Draft 22](https://github.com/R4-Laboratories/uor-r4/pull/22)

[codex] Fresh review found that the historical capture launcher checked the caller's device and its idleness but omitted comparison to the GPU UUID in the release. The captured device CSV matches the released UUID. The corrected launcher requires that equality before any device or output access, and its finite two-UUID test proves both refusal and admission. The measured capture used the original launcher with SHA-256 831fb3d30d4e0b0fe6e3f62ece315182326e3f6c88b9486ebba93bbf0879bf63. Reproduction with the corrected launcher requires a new release pin. [Executed launcher](https://github.com/R4-Laboratories/uor-r4/blob/1c56ecc1498d20ae0cb4201f061886ec66833d66/docs/loop/tasks/end-to-end-integration/codex-4383/run/capture.sh) · [Finite release test](run/capture-release-finite.sh)
