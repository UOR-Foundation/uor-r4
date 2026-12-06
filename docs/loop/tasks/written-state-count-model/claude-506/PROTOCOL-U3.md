# claude-506 PROTOCOL-U3 — the zero-layer control [claude]

Written and committed before any U3 training, including the 200-step throwaway. The spec is ORDER.md section U3 with its amendment (commit `6b0d725e`, coordinator ruling 23:43Z; pod per `7ce9810b`). Integer only. No model file, tape or token file in git.

## Trainer: a copy of claude-454's, two changes
- `u3-trainer/` is a byte copy of `docs/loop/tasks/end-to-end-integration/claude-454/butterfly-v4/` (claude-454 and the crates are untouched), with exactly this diff:
  - `Cargo.toml`: `uor-r4-native-vector` gets `features = ["butterfly-zero-layer-control"]` (the feature from `52f72e7e` that admits `layers = 0`).
  - `src/cuda_backend.rs`: the four trainer carry/shift buffers (`d_carry_state`, `d_shift_state`, `d_dh_carry_ws`, `d_dshift_ws`) and the two evaluator carry/shift buffers (`d_carry`, `d_shift` in the E1/Bar A evaluator) are allocated with `.max(1)` elements. At `layers = 0` each would otherwise be a 0-byte `cuMemAlloc`, which CUDA refuses. At `layers >= 1` the sizes are unchanged, so the change is a no-op for every existing configuration.
  - `.gitignore` (`target/`). Nothing else. `diff -r` against claude-454 shows only these lines (`u3-trainer/DIFF.txt`).
- The evaluator buffers are named here because they are carry/shift buffers of the same kind; the relay named "carry and shift device buffers" without a location. Disclosed.

## Inputs (pins are the trainer's own; all verified on Wick before staging)
Staged on the pod under `/workspace/c506/inputs/`, copied from Wick, the seven files the trainer reads from its corpus folder and nothing else. No `dev-test` file is copied, opened or hashed; the Wick corpus folder holds them and they stay there.
| Pod path | Source on Wick | sha256 |
|---|---|---|
| `corpus/train.tokens.u16` | proto2 `corpus/train.tokens.u16` | `ca3d57b6…9670` |
| `corpus/train.mask.u8` | proto2 `corpus/train.mask.u8` | `c90aaea4…f88292` |
| `corpus/dev-tune.tokens.u16` | proto2 `corpus/dev-tune.tokens.u16` | `99b714a6…0d9c78` |
| `corpus/dev-tune.mask.u8` | proto2 | `643fccbb…fd30199` |
| `corpus/dev-tune.novel.u8` | proto2 | `6239ac46…29fe4` |
| `corpus/dev-tune.absent.u8` | proto2 | `8860f193…cc658b` |
| `corpus/id-bytes.u8` | proto2 | `befb22f6…a48ac9` |
| `heldout.u16` | `inputs/chat-v0-p2/heldout.u16` | `e5f400b0…04cef` |
| `tokenizer.json` | the claude-453 chat tokenizer (as c0) | `a9fb13f7…ee377` |
| `m2-fresh256/inputs.json`, `labels.json` | project store `data/m2-fresh256/` (the m2-fresh256 dev panel c0's run also read; not a sealed panel) | pinned by the trainer (`1de2fc28…`, `3b5c5477…`) |
proto2 = `/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2`.

## The run
`c0`'s command (claude-454 `dispatch.sh` line 230) with `--layers 0` in place of `6` and no `--sft-mix-*` flags:
```
train-int --corpus-dir /workspace/c506/inputs/corpus --heldout /workspace/c506/inputs/heldout.u16 \
  --tokenizer /workspace/c506/inputs/tokenizer.json --m2-dir /workspace/c506/inputs/m2-fresh256 \
  --dim 1024 --layers 0 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16 \
  --carry-band 0 --vocab-table sorted --lookback 0 \
  --loss-k 64 --pretrain-tokens 200000000 --pretrain-stages 2 --sft-tokens 50000000 --sft-eos-shift 2 \
  --batch 170 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128 \
  --stage-ckpt-dir /workspace/c506/run/stages --out-ckpt /workspace/c506/run/z0.uorbfy04 \
  --out-replay /workspace/c506/run/z0_replay_fixture.json --out-report /workspace/c506/run/z0_report.json
```
- Config hash: sha256 of the argument list after `train-int` above, one argument per line, recorded in the run log before the run (`config.args`, `config.sha256`).
- Expected plan (from the U1 slicer, which replicates the trainer's stage plan and matched c0's stages 1 and 2 exactly): stage 1 70,333 dialogues, 1,145 steps; stage 2 71,328 dialogues, 1,145 steps; SFT (no mix, TRAIN `[200M, 250M)`) 35,008 dialogues, 571 steps; total 2,861 steps, `tokens_seen` 249,021,440. The records are exactly S250's (`afaf9181…`). A stage whose dialogues or steps differ from these is reported before any reading.
- Parameters expected: 8,477,696 (ORDER). The trainer's reported `param_count` is checked against it.
- Loss: pretrain on every non-BOS target; SFT on answer tokens with EOS 4x (as c0).

## Pod
- Vast only, through `scripts/pod/uor-pod`, one pod. The pool pod `vast-64285608` is BUSY with bet 3's timed arms (`uor-pod status` 23:5xZ), so a new one is rented: one RTX 4090-class GPU (5090 if that is the cheapest verified offer), `--hours 6`, bootstrapped at this branch's commit. Caps: at most 4 pods and $8/h across labs. Expected cost under $5; if the measured rate projects more than $20 the run stops and is reported.
- Build on the pod as claude-454's dispatch did: `cargo test --bins`, then `cargo build --release --features cuda` with `UOR_NVCC_ARCH=compute_<cap>` and `CUDA_DISABLE_PTX_JIT=1`.
- A completion watcher destroys the pod when the run ends or after 6 hours, whichever is first. The model, stage checkpoints, report, replay fixture and log are copied to Wick (`/mnt/plexpool/uor-r4-archive/c506/out/u3/`) and their sha256 checked there before `down`. No API key is read or printed.

## Throwaway (not a result; deleted)
Same command with `--pretrain-tokens 18000000 --pretrain-stages 1 --sft-tokens 0` and outputs under `/workspace/c506/scratch/` (about 200 steps). Acceptance check (i): it constructs, runs with no kernel error, and its logged window loss falls from the first logged window to the last. If not, U3 stops ("not run"), the pod is destroyed and I report. Its measured tok/s gives the projected cost, reported in one line before the full run.

## Scoring (Wick CPU, cores 12-15, nice 10)
- Scorer: `claude500-q0` from `claude-500/q0/` (blobs as U1's PROTOCOL), built in a copy under `u3-scorer/` whose `Cargo.toml` adds `features = ["butterfly-zero-layer-control"]` to `uor-r4-native-vector`; no other change. Its binary sha256 is recorded.
- Gates on `c0` first, as claude-500 stage 1: `scale` on the TRAIN slice, then `v4 --limit-targets 2000 --gate 1` at threads 4, 1, 4 (gate (a): the three masses files are identical; gate (b): the pre-gate passes). Then the full `v4` of `c0` on DEV-tune must give masses sha256 `41862131fe83152ca4efbdd34f94ba3a2e486e4d49e5c73ab6d6752d41efa7a0`. If not, STOP.
- The zero-layer model `z0` the same way: `scale` (its own k), the three gated `v4` runs, the full `v4` on DEV-tune (`out/u3/full-z0.u64`), then
  `tally $T --name z0 --masses full-z0.u64 --paired S250-kn1=… --paired S250-kn2=… --paired c0=<c500>/full-c0.u64` with `T` as U1 (DEV-tune c420 files and the clean-record mask).
- A model failing the pre-gate is "no result" (ORDER).

## Acceptance check (ii)
The trainer's own GPU evaluation reports DEV-tune micro-BPB (`best_dev_e1_all_micro_bpb`, on proto2's framed `dev-tune`, which is not the scorer's c420 DEV-tune). For `c0` that pair is E1 2,278,575 against the scorer's 2,584,079, a difference of 305,504. U3 is accepted if `|scorer(z0) − E1(z0)| ≤ 305,504`; otherwise "not run" and no reading. The scorer's gate (b) on `z0` is reported beside it. The number read is the scorer's.

## Reported
micro-BPB all and novel with bands; `e = z0 − 2,997,865` (S250 order-1 table) with the paired band from the `S250-kn1` pairing; `d` against c0 with its band (not against bet 3's sk16 run, which does not exist yet); the ORDER's reading of `e`; top-1; tokens seen; wall time; pod id, rate and cost; both acceptance checks; every deviation.

## Addendum (before any training): identical to bet 3's sk16 seed-20261128 arm except layers
Coordinator note 23:51Z: make the zero-layer run identical to claude-505's sk16 arm at seed 20261128 (PROTOCOL `da3ce8001`, branch `claude/bet3-q1-run`, `podrun.sh` sha256 `7e0114ee…e99c6dc`, arguments `NAME 16 20261128 200000000 2 50000000`) in everything but `layers = 0` and the buffer change. This section supersedes the run block above where they differ.
- **Run script:** `podrun-u3.sh` in this folder is claude-505's `podrun.sh` with `--layers 0`, the `u3-trainer` binary, the output root as an argument, `nvidia-smi --id=0` in the memory sampler, and the argument list written to `config.args` and hashed (`config.sha256`) before the run. Every `train-int` flag and value is claude-505's, in the same order; `CUDA_VISIBLE_DEVICES=0`, `CUDA_DISABLE_PTX_JIT=1`, the 5 s GPU memory sampler and the `PEAK_GPU_MIB` / `RUN_DONE` lines are kept. Full run: `podrun-u3.sh /workspace/c506/runs z0 20261128 200000000 2 50000000`. Throwaway: `podrun-u3.sh /workspace/c506/scratch t0 20261128 18000000 1 0` (deleted after check (i)).
- **Kernels:** the pod build of `u3-trainer` (nvcc 12.8, `compute_89`) gives cubin `butterfly_kernels_v4.sm_89.cubin` sha256 `1fa194441bb1fff05539526ca60db7fe7cc23bd92848d965b65047a311bfa6bc`, the same bytes as claude-505's. Binary `butterfly-v4` sha256 `5488a4f41bea959374eee64b0d2ad44ceae89c318c3d34ad15357969a7771f8b` (differs from claude-505's `3c1c66f5…`, as it must: the two-line buffer change and the feature). Host tests 23 + 5 passed on the pod.
- **Config comparison:** claude-505 hashes the report's `config` block with `seed`, `pkm_sub_keys`, `param_count` and the artifact fields removed. REPORT gives that hash for `z0` with `layers` also removed, and states whether it equals the sk16 value once claude-505 publishes it.
- **Differences I cannot remove** (each disclosed, none a train-int flag):
  1. `layers = 0` and the `.max(1)` buffers (the point of the unit).
  2. Crate source: claude-505 builds at `495d91582`; this build is at `12da4efb`. Between them `crates/uor-r4-native-vector` gained (a) `52f72e7e`, the `butterfly-zero-layer-control` feature, which this build enables, and (b) `9dc845acd` (AR027b), additive KV-read relation-transport code (`backward_heads_conditioned`, a local conditioner and two research methods) reached only when a native KV read with a relation transport is enabled. `c0`'s configuration has no KV read (`has_kv_read: false`), so (b) is not on this run's path. The CUDA kernels are byte-identical (above).
  3. Machine: a 2 x RTX 4090 Vast pod (`vast-64314681`, Hungary, $1.616/h), not the pool's 1 x 4090; only GPU 0 is used (`CUDA_VISIBLE_DEVICES=0`). The rental took a two-GPU offer, which I did not intend (I asked for `--gpu 4090`); it is inside the caps and I keep it rather than pay a second bootstrap.
  4. Paths under `/workspace/c506` instead of `/workspace/c505`.
- **S250 against claude-505's ranges.** claude-505 lists 176,695 BOS-started records in range and a summed span of 249,987,918 tokens; S250 has 176,669 records and 249,987,889 tokens. (i) Records: 176,695 − 176,669 = 26 = the one-token records stage 1 skips (claude-505: 70,359 in range, 70,333 used); stages 2 and SFT agree exactly (71,328; 35,008). S250 counts used records, so the 26 are the whole record difference. (ii) Tokens: the stage 2 and SFT spans are equal (99,996,045 and 49,994,863), and claude-505's stage 2/SFT starts and ends are each exactly 32 above S250's (100,002,343 vs 100,002,311; 199,998,388 vs 199,998,356; 200,004,938 vs 200,004,906; 249,999,801 vs 249,999,769), so claude-505 quotes those as positions in the file counted with the 64-byte (32-token) header and S250 as token indices. Stage 1's end follows that rule (99,997,013 = 99,996,981 + 32), but its start is quoted as 3, not 0 + 32 = 32. The 29-token difference is therefore 32 − 3: claude-505's stage 1 start is in token coordinates while its end is in file coordinates. On one coordinate system the stage 1 span is 99,996,981 in both, and the totals agree. The 29 is fully explained by that mixed coordinate, not by records; the 26 skipped one-token records lie inside S250's token span (its token count equals the summed spans), so S250 holds 26 tokens the trainer never reads as targets. I have not read claude-505's code that produced its 3; the reading above rests on the arithmetic.
