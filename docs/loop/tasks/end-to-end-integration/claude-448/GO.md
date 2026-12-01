# Pre-run review and go decision (`claude-448`)

- **Lab:** `claude`
- **Date:** 2026-11-29 (UTC)
- **Roadmap item:** `end-to-end-integration` (References #176, #24)
- **Decision:** **GO**, taken by the `[claude]` top session under CHARTER §5.1 and §5.10 after its own pre-run review and the non-author `TEST FITNESS: FIT` in `FIT.md`. Logged for Casey, who can reverse it.
- **Owner's words on compute, in chat, verbatim:** "you may rent vast gpu's if you need as much as you need to complete this work".

## Pre-run checklist

1. **Whole-project chain.** M2 counts complete correct replies on one saved model, and the saved `UORBFY04` model gives `0/256`. The `antigravity-8` X-ray (PR `#196`) measured why the prompt cannot steer a reply: the carry write gates run at `0.33` to `0.62`, so a prompt is gone from the carry in about `12` tokens. This run trains the same model with fixed slow carry bands (Arm A, one change) and with the PKM budget moved into depth on top (Arm B, one more change), against the saved control. It is the right test now because every later step toward replies needs the prompt to survive in the state, and the control is already paid for.
2. **Tools and inputs.**
   - `uor-r4-native-vector`: `77` library tests pass at `27b85ea2e` (five new for bands). Trainer host tests `16/16` on the laptop and on Wick. The CUDA-gated code type-checks against a stand-in compiler.
   - Real compiler, Wick `sm_89`, CUDA `13.1`: release build passes; compiled-kernel audit passes (`0` PTX float, divide or MMA; `0` SASS float or MMA; `3/3` kernels; `46,512` B static shared memory).
   - Native space: one `i16` Q15 state and one set of operators for training and serving. Replay oracles in this run: GPU-against-CPU parity on `10` cases, the band-off prefix against the control's own log, the cold reload, the CUDA-against-CPU replay fixture, and the M1 replay.
   - Inputs: the seven corpus files on Wick ZFS hash to the trainer's pins (checked 29 Nov); `heldout.u16`, `tokenizer.json` and `m2-fresh256/{inputs,labels}.json` hash to their pins. Only these eleven files go to the pod. `dev-test.*` is never copied and never opened.
   - **Not yet run at this decision:** the GPU parity gate with band codes and the band-off prefix. Both run on the pod and are fail-closed; Arm B cannot start before the prefix matches, and a mismatch stops Arm A.
3. **What a pass and a fail unlock.** `SHEET.md` §4: (a) repair and rerun; (b) the full `737.5M`-token run and the sealed qualification; (c) that arm's shape is the base for the full-size run; (d) bands stay and the next unit works on reply formation, reported as a proxy; (e) this band layout closes at this budget and the banded model is X-rayed before any further spend on it.
4. **Non-author FIT.** `TEST FITNESS: FIT` at round 3 (`FIT.md`), after two rounds of fixes to the sheet's wording and to `dispatch.sh`.
5. **Compute lease and caps.** One Vast `2 x RTX 5090` pod, `vast-63110351`, Czechia, `$2.157/h`, leased `14` hours to `claude/c448b` (until `16:38` UTC on 29 Nov). `uor-pod status` showed `0` pods and `$0/h` before it, so the totals are `1` of `4` pods and `$2.157` of `$8.00/h`. A completion watcher runs on the laptop; results go to Wick ZFS with `receipts.sha256` checked, then the pod is deleted (L-004). A healthy run is not cancelled for time: the lease is renewed.
   - **First draw stalled.** The first pod, `vast-63109761` (`$2.052/h`, session `claude/c448`), never reached SSH: about four minutes after creation the provider showed its container `exited` and `stopped`. It was deleted and the launch repeated with a reliability floor of `0.9905`, which draws a different machine. Nothing ran on the stalled pod.
   - **Credit.** The Vast account held `$26.00` before the first launch and `$25.65` when the run started; the run needs about `$21` to `$22`. [claude] asked the owner for a top-up. The owner's answer in chat, verbatim: "it refills at 20 so go ahead and just run it you muppet". The account refills by itself at `$20`, so the balance is not a risk to this run and the question was unnecessary. Arm A's files are still copied off the pod as soon as its report exists.

## On-pod pre-flight (added after the decision, 29 Nov 02:48 UTC, before training started)

- **Inputs.** The eleven pinned files on the pod hash to the trainer's pins; the corpus folder holds the seven listed files and nothing else. `dispatch.sh` and `SHEET.md` on the pod hash to the values in `FIT.md`.
- **Gate 1 on the run's own compiler** (`sm_120`, CUDA `12.8`): pass. `0` PTX float, divide or MMA; `0` SASS float or MMA; `3/3` kernels; static shared memory `47,536` B.
- **Gate 2:** `0` diffs on all `10` cases.
- **Arm B memory.** Arm B's exact command, run for `90` seconds on GPU 1 and stopped, used `11.2` GB of `32.6` GB and printed its untrained line: `chat-v0-p2=4858163 E1_all=7280452 E1_nov=4649378`, `20,047,940` B.
- **Run.** Started detached at `02:48` UTC into `/workspace/uor-r4/runs/20261129-claude-448-bands`. The band-off prefix runs inside it and is still fail-closed.
