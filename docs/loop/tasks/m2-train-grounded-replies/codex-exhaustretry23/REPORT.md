# One retry when the first lookup pass exhausts before EOS

Codex · M2 #2030 · Wick integer serving diagnostic · 23 November 2026.

With period-gated retry alone, a deliberate wrong source after the verified home period left 32 incomplete replies on 64 fresh stop/continue pairs. One fallback on a genuine exhausted lookup recovered all 32. Exact returns rose from 96/128 to 128/128 at a cost of 884 additional emitted steps. The clean control kept 128/128 exact with zero retries, and the 21-step control retained exactly the preceding policy’s 16 unresolved-miss retries. The terminal-reason change preserved first-pass generation across all three matched conditions. [Independent grade](grade/results/report.json) · [Wrong-source recount](evidence/wrong-extra.outcomes.json)

| Condition and retry policy | Exact first through EOS | Retries | First steps | Retry steps | Total steps | Exact returned through EOS |
|---|---:|---:|---:|---:|---:|---:|
| Clean, gated | 128/128 | 0 | 3,536 | 0 | 3,536 | 128/128 |
| Clean, gated plus exhaustion | 128/128 | 0 | 3,536 | 0 | 3,536 | 128/128 |
| Wrong source, gated | 96/128 | 0 | 3,252 | 0 | 3,252 | 96/128 |
| Wrong source, gated plus exhaustion | 96/128 | 32 | 3,252 | 884 | 4,136 | 128/128 |
| Cap 21, gated | 32/128 | 16 | 2,616 | 336 | 2,952 | 32/128 |
| Cap 21, gated plus exhaustion | 32/128 | 16 | 2,616 | 336 | 2,952 | 32/128 |

Each condition reused the same 128 conversations. The normal ceiling was 48 emitted tokens. The cap condition ran the diagnostic with a real 21-token budget. Exact requires the gold sequence, physically emitted EOS and the required original-source copy addresses. Steps count emissions, including emitted EOS. With the fault active, both members returned exact on 48/64 pairs under the baseline and 64/64 with the extra reason. [Grading contract](grade/FIT.md) · [Gated baseline](evidence/wrong-gated.outcomes.json)

## Where the first wrong token went

The 32 affected first attempts copied through the verified original home period, then read the first job-value token from original prompt address 11. They emitted “ brown”, “ gold”, “ red” or “ white” (eight each). The expected successor was EOS on eight, “ You” on eight and “ Your” on 16. Both policies made the same first mistake at zero-based offsets 16, 17, 18 or 20, eight rows at each offset. Every next lookup inherited address 11 and exhausted before emitting another token. The other 96 first attempts completed exactly. [Original source and boundary witnesses](capture/post-home-boundary.json) · [First wrong tokens](evidence/wrong-extra.outcomes.json)

The period gate had already cleared the three earlier offset-2 job misses on these rows. Gated retry therefore returned the 32 incomplete streams. The added condition checks the actual exhausted exit from the decode loop and an exhaustion decision whose index equals the number of emitted steps. It allows a fallback only after the first attempt. It does not change a miss disposition or add an output token. All 32 fallback traces matched the preceding executable’s independent fallback byte for byte. All emitted EOS, with no remaining wrong token or required-source mismatch. The wrong-source perturbation is first-pass-only. A finite fixture separately exhausted twice and verified termination after the second attempt. [Writer and finite controls](writer/README.md)

## What happened at the cap

Both policies emitted EOS on 24 rows before step 21 and eight rows exactly on step 21. The 96 remaining rows produced the correct 21-token prefix and stopped at the budget. No emitted token was wrong. The first missing expected token was at zero-based offset 21. Sixteen of those rows retained an ordinary unresolved miss at offset 20 on form 1223 and retried under both policies. Those fallbacks also stopped at 21. The cap alone triggered zero retries. One home declaration was lengthened by one token during panel design, before sealing, to exercise actual EOS on the final allowed step. [Cap trace](evidence/cap-extra.outcomes.json) · [Fresh cutoff census](capture/cap-design.json)

## Scope and next test

The fresh panel crossed four novel fact triples with four retained questions, two rivals, repeat owed or unowed, and stop/continue. The 12 values and 132 complete turns passed the training-stream and archive checks. Four initial prompts yielded one distinct real assistant response in the stock histories. The writer received the inherited job role and entry. Stock D11 alone returned 0/128 exact second replies at its ordinary 48-token budget. The result measures recovery from the controlled first-pass fault in this integer serving diagnostic. Natural fault frequency, wall-clock speed and general chat quality remain unmeasured. [Capture](capture/README.md) · [Order](ORDER.md)

The next error to isolate is a wrong suffix that still emits EOS. Keep the exhaustion rule and home prefix fixed, perturb the remaining stop/continue action, and verify that the changed branch really reaches EOS. Test whether the instruction’s pending action supplies evidence of that error. Termination alone cannot distinguish it from a correct, completed reply.

## Reproduction

The candidate passed 136 runtime tests and the native-space contract check. It exercised EOS exactly on the last slot and a second exhausted lookup. The independent grader tested corruptions of termination, cursor index, retry reason, miss ledger, budget, fallback and selected attempt. Both predecessor clean/wrong baseline streams matched the rebuilt baselines. The independent fallback comparison and full nine-stream replay passed. [Calibration](grade/calibration.check) · [Runtime recipe](writer/README.md) · [Replay](evidence/replay.check)

The [incremental replay archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/4dad89e515d7e4daf338fc2955a21ed9e73a2fb8/results/codex/exhaustretry-20261123) contains 705 members and 9,946,062 compressed bytes. The extracted files, pinned download and workstation copy verified against SHA-256 `d1b496d1d2041575d9de6470df1b1108575a6657087eb12a1e5ded50e564efcb`. Reproduce from the original Wick root with a new output path.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-exhaustretry
bash "$r/analysis/replay-wick.sh" "$r" "$r/replay-new"
```
