# REPORT: end-to-end-integration, claude-488 (Path A Stage 2: 300M-token `D87` English pretrain of claude-485 arm A, the in-trunk integer sparsemax attention trunk; probe479 gate on the untouched checkpoint): **GATE NOT MET. At "Assistant:" the `h_last` perceptron scores 624‰ of 1,024 rows (31/48 wordings) on `s300`, against a gate of 800‰; the label-shuffled maximum is 501‰. Across six snapshots it never passed 624‰ (563, 563, 606, 600, 570, 624). The attention picks stay as far back as an untrained model's (900–909‰ of picks ≥ 8 back, untrained 906–909‰). The averaged trunk state carries job versus home (847–921‰), but the last position does not. The instrument held: replay digest `632fdf28…` is equal on Wick GPU, Wick CPU and M1; M1 decodes 1,107 tok/s at 512 context. Per SHEET rule 5 the unit stops: no M2 fine-tune and no panel.**

## What did not work

- [claude] **The gate failed.** `s300` `h_last` perceptron 624‰ (639/1,024 rows), wordings majority 31/48; the gate (rule 3) is ≥ 800‰ and above the permuted maximum. It is above the permuted maximum (501‰), so the signal is real, but it is only about two-fifths of the way from chance (500‰) to the gate.
- [claude] **More English did not move it.** `h_last` perceptron by snapshot: s50 563‰, s100 563‰, s150 606‰, s200 600‰, s250 570‰, s300 624‰. Claude-485's 33M-token smoke checkpoint scored 637‰, and f0 (735M tokens, no attention) 559‰. Over 9× the tokens of the smoke, the number is flat within the noise of the probe.
- [claude] **The attention did not learn to look anywhere particular.** The share of picks at least 8 tokens back stays at 900–909‰ in every layer and snapshot; an untrained model gives 906–909‰ and claude-485's smoke 904–914‰. Support size (`mean_support_milli`) stays at about 4.0–5.2 picks of 8. The gates `g` moved from step 1 (`nonzero_g` 121–135/512 at step 1, 445–490 at step 10), so the path was trained; what it picks did not change shape.
- [claude] **Reading of the negative (instrument versus mechanism, §4.2):** the instrument is clean (below), so this is a mechanism result for this configuration: attention at layers 2/4/6/8 with `kv_sparsemax` top-8, trained on next-token English only, does not carry the told slot to the question position within 300M tokens. It closes this configuration, not attention. It does not say whether M2 fine-tuning would; that was not run (rule 5).
- [claude] Stopped early: none. Rule 4 did not fire (s150 606‰ is above its permuted maximum 488‰). Rule 4b could not fire (s100 → s150 gained 43‰).

## What changed

- [claude] `ORDER.md` records Casey's approval verbatim ("approved, launch Stage 2 training on Wick", 2026-12-05T01:14:26Z).
- [claude] `probe/stage2.sh`: the run command (claude-485's `smoke.sh` with only the named changes: `--pretrain-tokens`, `--pretrain-stages`, `--stage-ckpt-dir`, `--g-log-steps 10`, no `--max-steps`).
- [claude] `probe/snap-probes.sh`: per-snapshot probe479 and attn-stats, CPU, niced, pinned inputs. `probe/probe479.rs`, `build-probe.sh`, `gate-probes.sh`, `o6-scan.sh`, `parity-tests.sh` from the instrument gate.
- [claude] No source change to the trainer or the native-vector crate: everything was built from the pinned `9cc91e069` tree on Wick.

## Measurements

### Gate and snapshots (probe479, 1,024 rows, 48 wordings, leave one wording out)

| Snapshot | Tokens | `h_last` perceptron | wordings | permuted max | `h_last` centroid | `h_mean` perceptron | `q_last` perceptron | picks ≥ 8 back, layers 2/4/6/8 |
|---|---|---|---|---|---|---|---|---|
| f0 (reference) | 735M | 559‰ | 26 | — | 624‰ | — | — | — |
| claude-485 A s1000 | 33M | 637‰ | 32 | 513‰ | 585‰ | 740‰ | — | 904/906/907/914 |
| s50 | 50M | 563‰ | 28 | 495‰ | 567‰ | 863‰ | 485‰ | 902/905/906/909 |
| s100 | 100M | 563‰ | 27 | 576‰ | 540‰ | 883‰ | 506‰ | 901/907/906/907 |
| s150 | 150M | 606‰ | 28 | 488‰ | 562‰ | 847‰ | 680‰ | 901/907/905/905 |
| s200 | 200M | 600‰ | 29 | 519‰ | 540‰ | 852‰ | 562‰ | 901/906/904/904 |
| s250 | 250M | 570‰ | 24 | 492‰ | 582‰ | 921‰ | 573‰ | 900/905/904/903 |
| **s300 (gate)** | **300M** | **624‰** | **31** | **501‰** | 582‰ | 892‰ | 645‰ | 900/905/904/903 |

Untrained trunk: 908/908/906/909‰ of picks ≥ 8 back. Files: `evidence/snap/s*/`.

### Training

- 9,132 steps of 64 × 512 tokens, six stages of 1,522 steps each (rule 1h: each in 1,520–1,525, sum equal to the total). lr 8,192 at global step 200, 512 at step 9,132.
- Held-out chat-v0-p2 after each stage: 2,101,731 → 1,957,824 → 1,908,837 → 1,873,800 → 1,854,448 → 1,838,632 (micro-bpb); top-1 250‰ → 313‰. Still falling slowly at the end.
- Throughput about 4,940 tok/s alone on the 4090; stages 4 and 6 slowed by Shannon jobs that Casey gave priority (stage 6: 14,573 s against about 10,080). Wall time 18 h 18 min, $0.

### Instrument (rule 1) and final parity (rule 6)

- Before training: A s1000 replay digest `5eaf85d7…` on Wick GPU, Wick CPU, the probe binary's CPU path and the M1 build; O6 0 float, 0 divide, 0 MMA (89,996 PTX and 296,819 SASS lines); butterfly tests 97 pass, kit tests 43 pass; probe479 port reproduces f0 (559‰, 26) and fa (570‰, 27).
- Tiny 2-stage run (rule 1g): both stage checkpoints written; lr went 5,312 → 5,350 across the boundary and ended at 512 (`evidence/tiny/`).
- `s300` (`644652e6…`, equal to `model.uorbfy04`): replay digest `632fdf28916440051729fd621182f0f51b501c7369adb4f5393709fe3a9d8e35` on Wick GPU, Wick CPU and M1, 64 prompts (`evidence/final/o4-s300-*.json`).

### M1 speed (rule 7)

- `s300`, one core, 512 context, 128 generated, median of 5: 1,107 tok/s decode (bar ≥ 200), prefill 432 ms, 0 replay diffs. Laptop load average 10–15 during the run. Stage 1's A s1000 gave 1,111.

## Checks run at the head

- [claude] Binaries: trainer `c995ad6dd326c0f2132b41dc2dffdc3c08e1e4f741898468c2606cd5625b0fb4` (Wick, CUDA), probe `840d0f098dcc1d1a794baecbda6354a869fff1c1f027a84c788bc5ae89d8efbf` (Wick, CPU), M1 kit `423a2b171f3afeca39025aba3c9956c25790a54f1b7d74b0ab1d575e6c7d2cae`; pins in `evidence/gate/*.sha256`, `evidence/snap/*/inputs.sha256`, `evidence/final/m1-binary.sha256`.
- [claude] Corpus pin `ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670`, read only.
- [claude] `uor-harness loop pr-check` from the worktree after the last commit.

## Skills used

- [claude] `native-space-cycle`: one integer `UORBFY04` state; the same typed operators train and serve; the replay digest is the bit-identity oracle on three machines.
- [claude] `diagnose-before-compute` / own-the-diagnosis: the SHEET named the gate, the falsifier, the stop rules and what a pass and a fail unlock before compute.

## Still open

- [claude] Why the last position does not get the slot: the averaged state separates job from home at 850–920‰, so the fact is in the trunk; the attention picks never become selective. Rival explanations, untested: (a) next-token English gives no gradient that rewards reaching a told fact at a question; (b) the sparsemax support barrier starves `Wq`/`Wk` (Codex's NCQ finding); (c) 300M tokens at 10M parameters is still too little. A diff of `Wq`/`Wk` between `s50` and `s300` separates (b) from the others without training.
- [claude] The step-0 held-out number differs between the tiny run (4,333,322) and the real run (4,339,831) at the same seed. Not a replay fault (the three-machine digests agree); likely the evaluation sample depends on the token budget. Unchecked.
- [claude] Arm C at 300M is not run (it runs only if A passes).
- [claude] Next step is the owner's: Path A as specified does not reach Stage 3.

## Plain summary

We trained the attention version of the small Butterfly model on 300 million tokens of English for 18 hours on Wick, at no cost, and then asked whether its state at "Assistant:" tells a job question from a home question. It does so for 62% of rows; the bar was 80%. More training did not help: the score sat between 56% and 62% at every 50-million-token checkpoint. The attention layers trained, but they keep looking at the same spread of earlier tokens as an untrained model, so the fact never reaches the question. The model, its replays on three machines and its 1,107 tokens per second on the laptop are all sound. As planned, the unit stops here; no fine-tune and no test panel.
