# Pre-registration sheet: Stage 2 of Path A, a real `D87` English pretrain of claude-485's attention trunk (arm A) on Wick, then probe479 on the untouched checkpoint (`claude-488`)

Status: DRAFT for the owner's approval of budget and cadence. No training starts before that approval and a non-author FIT.

## 1. Why this run now

- [claude] claude-479 showed that the no-attention `f0` trunk is at chance at `"Assistant:"`: `h_last` perceptron 55.9% (26/48), centroid 62.4%, leave-one-wording-out over the 48 spent job/home wordings, while the question's own tokens carry 81.6%. The question's meaning does not reach the answer position.
- [claude] claude-485 (merged `9cc91e069`) built causal integer sparsemax attention inside the `UORBFY04` trunk at layers 2/4/6/8 and passed every parity oracle. Its 1,000-step smoke (32.8M tokens) is too short to tell anything: its picks were no more local than random init, and probe479 was not run.
- [claude] This stage asks one question: after a real English pretrain, with no M2 data at all, does the attention trunk carry job versus home to `"Assistant:"`?

## 2. The real conversation (what must be answered)

Shape only; the panel values stay on Wick. A user tells the model a job and a home in one turn, then later asks a paraphrased question ("What do I do for a living?", "Where's home for me?"). At the `"Assistant:"` token the trunk must already know which of the two was asked, or the exit read cannot pick the right stored span. probe479 measures exactly that, on 48 wordings the model has never been trained on.

## 3. Design

**Unit id:** claude-488 (claude-486 restored main's build, #4476 merged; claude-487 is the CI gate, #4485).

**Trunk:** claude-485 arm A unchanged: `D = 512`, 10 layers, ReGLU ×4, PKM 8 × 32, attention at layers 2/4/6/8 (4 heads × 64, per-head integer QK-Norm, top-8 + integer `kv_sparsemax`, 512-entry causal ring, `g` starts at 0), exit head `kv-ptr-adv` with `--kv-trunk-grad`. 10,298,625 parameters.

**Start:** fresh from step 0 with the same seed (20261128), not a resume of the smoke's step 1,000. [claude]'s reasons: the trainer has no resume path (no optimizer-state load), and the smoke's schedule had already decayed to lr_q8 512, so a resume would mean a second warmup on a half-trained state. Fresh start costs 1,000 steps (~1.8 h) and gives one clean schedule.

**Binary:** the claude-485 kit at `main` `9cc91e069`, rebuilt on Wick. The Stage 1 build directory (`c485/src`, `target-cuda`) is gone from Wick, so the exact Stage 1 binary no longer exists. The rebuild must pass the instrument gate (§4, rule 1) before any training step.

**Data:** `D87` English, the corpus `fa` and `f0` trained on: `20261127-antigravity-gate0-d87-proto2/corpus/train.*` (737.5M tokens; `train.json` carries the pin `ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670`; the run script checks `train.json` contains it and pins the sha of `train.tokens.u16` before launch). No M2 or panel data. Disjoint contiguous spans per stage, no token seen twice.

**Budget (proposed): 300M tokens.** Batch 64 × seq 512 = 32,768 tokens per step, so 9,155 steps. At the smoke's measured ~5,000 tok/s that is ~16.7 h of training plus stage saves. For scale: `f0` saw 735M tokens (the whole train split) at `D = 1024`, 6 layers.

**Schedule:** `schedule_lr_q8_v4` over all 9,155 steps, one global schedule across stages: warmup 512 → 8,192 over steps 0–200, linear decay to 512 at the end. `--lr-q8 8192 --wd-shift 20 --eps 16`, as Stage 1.

**Snapshots: every 50M tokens, six in all** (`--pretrain-stages 6 --stage-ckpt-dir`), about every 2.8 h: s50, s100, s150, s200, s250, s300. 20.6 MB each.

**Command shape** (claude-485's `smoke.sh`, changed only where named): `train-int … --pretrain-tokens 300000000 --pretrain-stages 6 --stage-ckpt-dir $RUN/snap --attn-layers 2,4,6,8 --exit-head kv-ptr-adv --kv-trunk-grad --smoke --step-log … --g-log-steps 10`, no `--max-steps`. `--smoke` only skips the M2, free-running and checkable evals (`main.rs:2389`, `2818`); it changes no step count, data path or schedule. It is kept because those evals read M2 data, which this stage must not touch.

**Data span:** stage *i* (1–6) trains on `train.tokens.u16` tokens [50M·(i−1), 50M·i), contiguous and disjoint (`main.rs:2431–2455`). Tokens 300M–737.5M are not read.

**Per snapshot (CPU, beside the run, 2 jobs):**
- `attn-stats` on the 64 O4 prompts: mean sparsemax support and the ‰ of picks ≥ 8 back, per layer, against the random-init live checkpoint (906–909‰).
- `probe479` (claude-479's module, ported into the claude-485 kit): `h_last` and question mean-pool, centroid and averaged perceptron, leave-one-wording-out over the 48 spent wordings (claude-469/473/476/478 panels, 1,024 rows), with the permuted-label maxima.

**Controls and baselines (all probe479, no training):**
- `f0` and `fa` through the new build must reproduce claude-479's counts exactly (instrument check of the port).
- Stage 1 smoke checkpoints A s1000 and C s1000: the 33M-token baseline with and without attention.
- Final A with every attention `g` set to 0 at inference: reported only if a small g-zeroing tool is added (none exists in the kit today); never a gate (an ablated trunk is off its own distribution).

## 4. Predictions and decision rules (set before any loss is seen)

1. **Instrument gate, before step 1.** Any miss stops the unit before training.
   - (a) The rebuilt training binary replays Stage 1's A s1000 to digest `5eaf85d7…` on Wick GPU and Wick CPU.
   - (b) It passes the O6 PTX/SASS scan: 0 float, 0 divide, 0 MMA.
   - (c) It passes the kit's CPU/CUDA parity tests (O1–O3, O5).
   - (d) The probe479 port reproduces `f0` 26/48 (perceptron) and 30/48 (centroid), and `fa` 27/48 and 27/48, at `h_last`.
   - (e) Attention path inside the probe binary: the probe binary's own CPU `replay-digest` of A s1000 equals `5eaf85d7…`. That digest covers every attention layer through the same prepared operator (`ButterflyV4Prepared`) that probe479 steps. Then probe479 on A s1000 runs on the trained-read path and its JSON reports `h_last` from `x_trunk`.
   - (f) Pins: `sha256` of the training binary and the probe binary are written into the REPORT before launch. Every probe JSON carries the probe binary's sha, and the run script refuses any other.
   - (g) Stage save and one global schedule. `--max-steps` refuses more than one stage (`main.rs:2479–2486`), so this is checked on a tiny run, not a capped real one.
     - Command: the real command with only `--pretrain-tokens 8388608 --pretrain-stages 2` changed, which gives 2 stages of about 128 steps.
     - Pass: `snap/stage1.uorbfy04` and `stage2.uorbfy04` are written.
     - Pass: the step log's `lr_q8` rises without a restart across the stage boundary. Stage 2's first step must not fall back to 512: warmup is `min(200, total)` steps of one schedule over both stages (`main.rs:2488–2492`, `2632`).
     - This run's GPU time also serves as the 20-step throughput and memory profile.
   - (h) The real run's numbers, read from its own log, not assumed. Pass: the six per-stage step counts sum to the logged total, and each is between 1,520 and 1,525 (`steps = (shortest lane − 1) / 512`, `main.rs:344`; 50M tokens over 64 lanes averages 781,250 per lane, and greedy packing can leave the shortest lane up to one dialogue short). The REPORT then gives `lr_q8` at gstep 200 (expected 8,192) and at the last step (expected 512). A miss is an instrument finding, reported before any probe reading.
2. **Run health** (as Stage 1 rule 3): Δg nonzero in all four layers at step 1; no saturated or frozen loss; stop if throughput stays under half the profiled rate for 10 minutes or GPU memory exceeds the profile by 20%.
3. **Gate (owner's): the final s300 checkpoint, untouched.** PASS if the `h_last` averaged perceptron scores ≥ 800‰ of the 1,024 rows, leave-one-wording-out (the unit claude-479 and the owner use: `f0` 559‰ = 55.9%), AND above its own permuted-label maximum. The count of wordings it gets right by majority (`f0` 26/48) is reported beside it.
   - 800‰ is the floor of the owner's "80–85%+" range, not a margin above it; 850‰ is the top.
   - `h_last` is the trunk output (`x_trunk`) at the last prompt position, never the exit head's query `q`, which is reported separately.
   - The centroid, question mean-pool and every snapshot are reported beside it. The gate reads s300, not the best snapshot.
   - A PASS reads "this pretrained trunk separates job from home at `"Assistant:"`", not "attention causes it" (no matched arm C here).
4. **Early stop, no learning (saves up to ~8 h).** Stop after s150 if, at both s100 and s150, the `h_last` perceptron is at or under its permuted-label maximum AND every layer's ≥ 8-back pick share is within 10‰ of the random-init value. Reported as "attention learned no read pattern in 150M tokens in this configuration", then diagnose (gain, LR, width, placement) before any further run.
4b. **Early stop, plateau (the owner's "stop if it plateaus").** Stop after s200 if s200 is under 800‰ and the `h_last` perceptron gains less than 20‰ from s100 to s150 and less than 20‰ from s150 to s200. Reported as "plateau below the gate in this configuration"; a configuration negative, not a mechanism one.
5. **After the gate, the unit stops.** PASS: propose Stage 3 (M2 fine-tune of this trunk plus `kv-ptr-adv`, then one fresh sealed blind panel) to the owner. FAIL: diagnose why from the snapshot curve and attention stats; no M2 fine-tune and no panel.
6. **Final parity:** s300's replay digest is equal on Wick GPU, Wick CPU and the M1 laptop (O4's 64 prompts).
7. **Speed** reported on M1 at 512 context (Stage 1 bar: ≥ 200 tok/s).

## 5. Rival explanations and falsifiers

- **"Any 300M-token trunk would separate; attention is not why."** Not ruled out by arm A alone. `f0` (no attention, 735M tokens) did not, but its shape differs. The fair control is arm C at the same 300M tokens. [claude] proposes running it only if A passes, so the owner can decide whether Stage 3 needs the attribution.
- **"probe479 measures memorized surface words."** The 48 wordings were never trained on here (no M2 data), and the probe is leave-one-wording-out.
- **"The port changed the probe."** Rule 1(d) pins the port to claude-479's own `f0`/`fa` counts.

## 6. Budget

- Compute: Wick's own RTX 4090, $0, no pod (D94). Smoke profile: A peaks at 8,390 MiB at batch 64. Wick's GPU had 4 MiB in use and no process at 21:06Z. Launch only if free memory exceeds the 20-step profile plus 2 GiB.
- Wall: ~1.5 h rebuild and instrument gate, ~17 h training, ~1 h final parity and probes. About 20 h in all.
- Disk: Wick `/` 302 GB free; `/tmp` 80% full, so `TMPDIR` is the run directory. Six snapshots 124 MB. The M1 laptop has ~13 GB free: the laptop replay build goes in one target dir, deleted after.

## 7. What is committed

- This sheet, the ORDER, the REPORT, the probe479 port, the run script, step logs, `attn-stats` and probe JSON per snapshot, parity digests.
- Not committed: checkpoints, corpus, panel inputs or labels.

TEST FITNESS: FIT (non-author fresh context, 2026-12-04. Round 1 at 6f2aaf6: NOT FIT. Blocker: the probe-port check never ran the attention path; fixed by rule 1(e), the probe binary replays A s1000 to 5eaf85d7. Should-fix taken: h_last is x_trunk, never q (rule 3); the owner's plateau stop (rule 4b); binary sha pins (1(f)); --smoke stated; a schedule check. Nits taken: attribution wording, 39/48 as the floor, the full corpus hash and token span. Round 2 at c0493bd: NOT FIT. Blocker: a capped 20-step dry run cannot show the decay end or a stage save, and --max-steps refuses stages; fixed by 1(g), a tiny 2-stage real-flag run, and 1(h), counts read from the real run's log. Nit taken: probe tree drift check. Round 3 at aea11b4: FIT. Nit taken: the step band is 1,520–1,525, with its formula. Author correction after FIT, before any training: the instrument-gate probe of `f0` returned 559‰ and 26/48, which showed the owner's 55.9% is the per-row score, not wordings; the gate and plateau rule now use per-row ‰ (800‰, 20‰), and wordings are reported.)
