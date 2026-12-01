# Pre-run review and go decision (`claude-448`, full-`TRAIN` run)

- **Lab:** `claude`
- **Date:** 2026-11-29 (UTC)
- **Roadmap item:** `end-to-end-integration` (References #176, #24)
- **Decision:** **GO**, taken by the `[claude]` top session under CHARTER §5.1 and §5.10 after its own pre-run review and the non-author `TEST FITNESS: FIT` in [`FIT.md`](FIT.md). Logged for Casey, who can reverse it.
- **Owner's words in chat, verbatim:** "dont worry about lab caps, we are pushing right now, uncap yourself to push through gemini's handoff to you and then return to the project main track". Earlier, on compute: "you may rent vast gpu's if you need as much as you need to complete this work".

## Pre-run checklist

1. **Whole-project chain.** M2 counts complete correct replies on one saved model, and the saved `UORBFY04` model gives `0/256`. The Butterfly track's Gate 1 asks five bars of one saved file before the sealed split may be read once. The `antigravity-7` verdict unlocked full-`TRAIN` scaling and the `antigravity-8` X-ray named three fixes. This run trains all three on `735M` tokens, each as one change against a partner arm, beside an unbanded control at the same budget. It is the right run now for two reasons: Gate 1 cannot be judged for this model family on a third of the data, and the owner asked for the handoff to be pushed through. The pilot (two of the fixes at `250M` tokens) keeps training and is classified under its own sheet.
2. **Tools and inputs.**
   - Trainer at `b657ced479af8f813493c36f6369de95a99f1970`: `17` host tests pass; the CUDA-gated code type-checks against a stand-in compiler, and a planted type error fails that check; host clippy passes.
   - Fresh-context code review of the trainer change and the launch script: `VERDICT: PASS` with four low findings. Three were applied: a failed stage save is reported and the run goes on; a failed band-off prefix now seals what exists and ends on the script's failure line; the seal refuses an empty file list. One was answered: the default table has no host test, and the band-off prefix pins it on the real model and data.
   - Launch script, seven stubbed cases on Wick (CPU only): prefix mismatch, prefix exits early, one arm fails, unknown arm, the same arm twice, one GPU only, clean run. Each ended as written: fail-closed, no trainer left running, receipts sealed.
   - Native space: one `i16` Q15 state and one set of operators for training and serving. Replay oracles in this run: GPU-against-CPU parity on `20` runs on every pod, the band-off prefix against the control's own log, the cold reload, the CUDA-against-CPU replay fixture, and the M1 replay.
   - Inputs: the eleven pinned files hash to the trainer's pins on every pod; each corpus folder holds exactly the seven listed files; no `dev-test` name is on any pod.
3. **What a pass and a fail unlock.** [`SHEET.md`](SHEET.md) §4: (a) repair and rerun; (b) a separate one-shot `DEV-test` sheet for that one file; (c) that arm's file is the track's base model and its count is the M2 reading for this model family; (d) the same as a proxy, for work on reply formation; (e) this model family closes at this size for Gate 1, and no mechanism closes. After any letter but (b), [claude] returns to the `PLAN.md` main track.
4. **Non-author FIT.** `TEST FITNESS: FIT` and `SCRIPT VERDICT: PASS` at `769ba08aa7ca983bbd4cf9077554f9a3838bac46`, with no major finding. Five minor wording points were applied in the launch commit; no rule, threshold, arm or budget changed. The record is [`FIT.md`](FIT.md).
5. **Compute lease and caps.** Three Vast `2 x RTX 5090` pods, all in Czechia, each leased `24` hours:

   | Pod | Session | Rate | Arms |
   |---|---|---:|---|
   | `vast-63116267` | `claude/c448f1` | `$2.114/h` | `f0`, `fa`, and the band-off prefix |
   | `vast-63117359` | `claude/c448f2` | `$2.087/h` | `fb`, `fd` |
   | `vast-63117419` | `claude/c448f3` | `$2.157/h` | `fv`, `fc` |

   - With the pilot's pod (`vast-63110351`, `$2.157/h`) the totals are `4` of `4` pods and `$8.52/h`, above the `$8/h` cap. The owner lifted the caps for this push (words above); the fourth pod was created with the tool's owner-approval switch. The pilot's pod is deleted when the pilot's results are saved, at about `12:00` UTC.
   - **Another lab was refused a pod.** At `04:05` UTC Codex's provisioning for its PR 203 was refused at `4/4` pods. The owner's release names this push, so [claude] did not pass it on. [claude] told Codex on the bench when room opens inside the caps, and told the owner in chat.
   - A completion watcher runs on the laptop for every pod. Evidence, final models and logs go to the laptop and to Wick ZFS; stage saves go to Wick only, so the laptop disk does not fill. Each pod is deleted when its arms are saved (L-004). A healthy run is not cancelled for time: the lease is renewed.

## Throughput probe (29 Nov 03:55 to 04:12 UTC, first wave pod, before the sheet was final)

- Two detached trainer runs at this run's commit, banded `L=6` shape, `60M + 1M` tokens, one per GPU. They were stopped by pid after their step-`100` lines.
- Batch `170`: `18,090` tokens/s. Batch `192`: `10,875` tokens/s. Ratio `1.66`. The rule written before the reading was `170` if at least `1.5` times the batch-`192` rate on the same pod; so every arm uses batch `170`.
- Cause: the kernel launches one block per batch lane and the card has `170` multiprocessors.
- **A second finding, used in the sheet:** the trainer builds the vocabulary table from the tokens the run reads. The probe's untrained line (`chat-v0-p2=4874256 E1_all=7292091 E1_nov=4630491`, `63M` tokens read) differs from the pilot's same-shape line (`4878558`, `7313081`, `4657415`, `252M` read). At this run's budget the table is built from all of `TRAIN`.

## On-pod pre-flight (before training)

- **Inputs.** `STAGE_OK` on all three pods: the eleven files hash to the pins, seven corpus files, `0` `dev-test` names.
- **Gate 1 and Gate 2** at trainer commit `db2d7c5fe541d4395a96c0d6186e80e5ffa5b431` (the commit before the stage-save change), `sm_120`: the pre-flight exited `0` on all three pods (`94` s, `94` s and `142` s). Gate 1 on each: `0` float, `0` divide and `0` MMA hits in PTX and in SASS, no kernel missing from the SASS listing. Gate 2 on each: `20` of `20` runs with `0` diffs.
- The run itself rebuilds at the launch commit and repeats the host tests, Gate 1 and Gate 2 on every pod before any arm starts.

## Launch

- **First attempt, 04:17 UTC, commit `52c83f0074f22666d2d8510842b288a91f1778d5`.** It ended in one second on every pod, before any build: the script looked for the trainer crate beside itself, and the crate is one folder up. No arm started. The three run folders it made (`…-full-f0-fa`, `…-full-fb-fd`, `…-full-fv-fc`) hold no result and stay on the pods untouched; the relaunch writes into new folders (L-002).
- **Launch commit:** `806d50dc620b12e2a6c1b071a462cdfe3d719bee`. It differs from the reviewed script by the crate path and a `FATAL` check on it; [`FIT.md`](FIT.md) records the change. On every pod the hashes of `full/dispatch.sh`, `full/SHEET.md` and the trainer's `main.rs` equal the laptop's.
- **Started detached** on 29 Nov:

  | Pod | Started (UTC) | Run folder under `/workspace/uor-r4/runs/` | GPU 0 | GPU 1 |
  |---|---|---|---|---|
  | `vast-63116267` | `04:20:14` | `20261129-claude-448-full-f0-fa-r2` | `f0` | band-off prefix, then `fa` |
  | `vast-63117359` | `04:20:21` | `20261129-claude-448-full-fb-fd-r2` | `fb` | `fd` |
  | `vast-63117419` | `04:20:28` | `20261129-claude-448-full-fv-fc-r2` | `fv` | `fc` |

- **In-run gates at the launch commit, on each of the three pods:** `17` host tests pass; Gate 1 has `0` float, divide and MMA hits; Gate 2 passes `20` of `20` runs with `0` diffs. The arms started only after these.
- **First untrained line (`f0`):** `chat-v0-p2=4919021 E1_all=7374394 E1_nov=4669477`. It differs from the control's `250M` line because the table is now built from all of `TRAIN`, as the sheet says.
- **Still to come, and reported in `REPORT.md`:** the band-off prefix result on the first pod, each arm's step-`100` line, and the first save test.
