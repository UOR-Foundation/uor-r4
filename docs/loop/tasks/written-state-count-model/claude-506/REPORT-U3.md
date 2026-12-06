# claude-506 REPORT-U3 — the zero-layer control [claude]

Run under `PROTOCOL-U3.md` (commits `12da4efb`, addendum `58f32f2d`), one training run, no rerun and no parameter change. Integer only. Evidence: `u3-evidence/`. No model, tape or token file in git; the model is on Wick at `/mnt/plexpool/uor-r4-archive/c506/out/u3/pod/z0/` (sha256 list in `u3-evidence/train/MODEL-SHA256SUMS`).

## Result (micro-BPB on c420 DEV-tune, 10,807,417 targets; bands are the Q0 record bootstrap, 1,000 resamples, seed 4390)
| model | all | all band | novel | novel band | top-1 |
|---|---|---|---|---|---|
| **z0** (layers 0) | **3,028,415** | 2,996,769 .. 3,058,170 | **3,116,224** | 3,082,332 .. 3,145,160 | 180,510 ppm |
| S250 order-1 table (kn1) | 2,997,865 | | 3,129,730 | | 184,425 ppm (U2) |
| S250 order-2 table (kn2) | 2,392,245 | | 2,606,061 | | 332,191 ppm (U2) |
| c0 (layers 6) | 2,584,079 | | 2,806,165 | | 309,357 ppm |

Paired differences (z0 minus other, record-paired bootstrap):
- **e = z0 − S250 kn1 = +30,550** (all), band **+25,564 .. +35,259**; novel −13,506, band −15,218 .. −11,823 (z0 is better than the order-1 table on novel targets and worse on all).
- z0 − S250 kn2 = +636,170, band +623,662 .. +649,485 (novel +510,163, band +499,938 .. +520,913).
- d = z0 − c0 = +444,336, band +434,142 .. +455,141 (novel +310,059, band +303,000 .. +317,779).
- Clean records only (1,545 records without found windows): z0 all 3,286,833, band 3,246,478 .. 3,329,668.

**ORDER reading.** In bits per byte, e = +0.031, band +0.026 .. +0.035: e ≤ 0.10 and the band lies wholly inside ±0.06. By the ORDER's rule the context-row arm goes next. Read plainly: with no trunk layers, this trainer's model reaches the order-1 count table within 0.035 bpb on all targets and does better than it on novel ones; the six trunk layers of `c0` are worth 0.44 bpb over it, and `c0` itself is 0.19 bpb short of the order-2 table (U1).

## Acceptance checks
- **(i) Throwaway:** PASS. 203 steps on 17.3M tokens (`podrun-u3.sh … t0 20261128 18000000 1 0`): window loss (q15) 1,361,624 at step 100, 430,124 at 200, 357,304 at 203; rc 0; no kernel error; 180,240 tok/s. Deleted after the check (its log is not kept in git).
- **(ii) Scorer against the trainer's GPU eval:** PASS. Trainer `best_dev_e1_all_micro_bpb` for z0 = 2,924,057 (final stage, also its best); scorer 3,028,415; |difference| = 104,358 ≤ 305,504 (the c0 pair: E1 2,278,575, scorer 2,584,079). The two read different DEV-tune framings (proto2's vs c420's), as for c0. Scorer gate (b) on z0: PASS (pre-gate unit and floor; 2,000 positions, 0 disagreements, 0 parity failures, strict argmax 2,000 of 2,000, 0 ties).
- **Scorer reproduces c0 first:** gate (a) three identical masses (threads 4/1/4, `4b659b4a…`, the same as claude-500's); gate (b) PASS; full DEV-tune masses `41862131fe83152ca4efbdd34f94ba3a2e486e4d49e5c73ab6d6752d41efa7a0` exactly. z0 gate (a) masses `65bfeef8…` at all three thread counts; full masses `69d69755…`; scale picked k = 0 for both.

## Training
- Binary `butterfly-v4` `5488a4f4…`, cubin `1fa19444…` (same bytes as claude-505's). Run `podrun-u3.sh /workspace/c506/runs z0 20261128 200000000 2 50000000`; `config.args` sha256 `c36c5acd39efe1359131328024aec2c9eb227dc708b14f658cc1b7d2b5ea5038`.
- Report `config` with `seed`, `pkm_sub_keys`, `param_count`, `layers` and the artifact fields removed (`jq -S -c`, sha256): `672ee90b5fc910541943723ac647e8e03f5a5324dcd79eb9cbce5e186aa5e445`. To compare with claude-505's sk16 value once it is published (their hash keeps `layers`; theirs must be recomputed without it, or `layers` put back, for a like-for-like check).
- Parameters 8,477,696 (ORDER's number). Stages as planned: 70,333 / 71,328 / 35,008 dialogues; 1,145 / 1,145 / 571 steps; `tokens_seen` 99,660,800 + 99,660,800 + 49,699,840 = **249,021,440**; supervised targets 99,590,663 / 99,589,679 / 32,256,457.
- Window loss (q15) at stage ends 317,113 / 312,744 / 335,067 (SFT is answer-only, EOS 4x, so its loss is on a different target set). Trainer E1 all after each stage: 3,010,831 / 2,984,503 / 2,924,057.
- **Wall time 1,365 s** (stage walls 554 / 553 / 240 s), 179.8k tok/s pretrain, 206.4k tok/s SFT, peak GPU memory 1,772 MiB.
- Model `z0.uorbfy04` sha256 `c464a4bad27383b8d6e2b97d7b7520216d52e5e5caa8a53708c79ab7089cef84`, 16,963,652 bytes.

## Pod and cost
`vast-64314681`, 2 x RTX 4090, Vast Hungary, $1.616/h, created 23:48Z, SSH 23:49:42Z, deleted 00:27:10Z; uptime 2,310 s: **$1.04**. All ten run files were copied to Wick and checked file by file (sha256 on both sides) before the delete. Total U3 compute: this pod plus Wick CPU for scoring.

## Deviations
1. The rental took a two-GPU offer ($1.616/h) though I asked for one 4090; kept, GPU 0 only (`CUDA_VISIBLE_DEVICES=0`). Disclosed in the addendum before training.
2. The completion watcher copied and verified the files at run end but its `uor-pod down` failed (it lacked `--lab`/`--session`); I ran the delete by hand about two minutes later, so the pod idled about two minutes longer.
3. The first upload of `podrun-u3.sh` to the pod arrived empty (sha256 `e3b0…`, the empty file) and the launch in that command did nothing; I re-uploaded (sha256 `acd8f774…`, equal to the committed file) and launched. No run started from the empty file.
4. `m2-fresh256` came with `uor-store get data/m2-fresh256/`, which also fetched `manifest.json` and `plan.json`; I deleted those two so the folder held only the two pinned files (`1de2fc28…`, `3b5c5477…`).
5. c0's full v4 took 5,205 s on Wick (claude-500: 1,850 s), with other load on Wick; z0's took 2,934 s. Same masses, so timing only.
6. In the committed copies of `scale-c0.json`, `scale-z0.json` and the scripts, home-directory paths are written as `~` / `$HOME` (repository rule); nothing else in them is changed.
7. The throwaway read 17.3M tokens in 203 steps (1 stage, no SFT), not exactly 200 steps.
