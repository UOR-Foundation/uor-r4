# claude-508 PROTOCOL — context rows, fixed before any training [claude]

ORDER: `ORDER.md` in this folder. Where the two differ, the ORDER wins. Nothing here was tuned on DEV-tune. No training of arm X has run when this file is committed; the build hashes of §6 are added, as an amendment and before the first full run, when the pod build exists.

## 1. Code
- Model crate: `crates/uor-r4-native-vector`, files `butterfly_context_rows.rs` (the row function) and `butterfly_rotor_v4.rs` (table, forward add, backward fold, AdamW slice, codec bit 64, prepared serving). A model without the table is unchanged: same file bytes, outputs, gradients and optimizer rounding stream (crate tests `context_row_tests`, 185 passed).
- Trainer: `trainer/` in this folder, a copy of `docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/` as it is on `origin/main` `6558b607` (bet 3's "E10 build", claude-505 PROTOCOL §6a), plus the context-row read. `trainer/DIFF.txt` is the whole difference in `src/`. The flag is `--context-rows`; without it the trainer builds the model bet 3's runs build.
- Scorer: bet 3's `claude-500/q0` source, unchanged, rebuilt from this branch so that it links the changed crate. It serves each record from a fresh `ButterflyV4Prepared` session, which now carries the row history; no scorer line changes.

## 2. The six seeds of the row function
`seed(n, p) = splitmix64(0xC508_0000 + 2n + p)`:

| n | p | seed |
|---|---|---|
| 2 | 0 | `0x13f6cde31c13ce6c` |
| 2 | 1 | `0x363fc6217dcd58b4` |
| 3 | 0 | `0x22ec128bd26a302b` |
| 3 | 1 | `0xf92bc106ec4c9ea1` |
| 4 | 0 | `0x49e0da7e5469727e` |
| 4 | 1 | `0x2eb1f8826e6851b9` |

Row inside block n − 2: `splitmix64(code XOR seed) >> 46`. Sign of coordinate d: −1 when bit 63 of `splitmix64(seed XOR d)` is set.

## 3. The run command
`podrun.sh NAME SEED 200000000 2 50000000` (sha256 in §6). It is claude-505's `podrun.sh` for `sk16` with one added flag, `--context-rows`:

```
train-int --corpus-dir <proto2 corpus> --heldout <chat-v0-p2/heldout.u16> --tokenizer <tokenizer.json> --m2-dir <m2-fresh256>
  --dim 1024 --layers 6 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16
  --carry-band 0 --vocab-table sorted --lookback 0
  --loss-k 64 --pretrain-tokens 200000000 --pretrain-stages 2 --sft-tokens 50000000 --sft-eos-shift 2
  --batch 170 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed {20261128, 20261205, 20261206}
  --context-rows
  --stage-ckpt-dir … --out-ckpt … --out-replay … --out-report …
```

Inputs: the eleven files the trainer pins by SHA-256 (seven proto2 corpus files, `heldout.u16`, `tokenizer.json`, two `m2-fresh256` files). No `dev-test` file goes to a pod. Token ranges, data order per seed and the vocabulary table are claude-505's (its PROTOCOL §2 and §3): the stage plans are built before the model, and the flag does not enter them.

**Config hash.** Per run, the sha256 of the report's `config` block with `seed`, `param_count`, `context_rows`, `context_row_table_params`, `init_sha256_without_context_rows` and the artifact fields removed. It must be the same for the three runs, and equal to the same hash taken over bet 3's `sk16` reports once `pkm_sub_keys` is also removed from both (their value is 16 as well; it is removed only because their rule removes it).

## 4. Checks, and where each is shown
1. **No random draw, nothing else moved.** Crate test `zero_table_draws_no_random_numbers_and_changes_no_output_gradient_or_update` (a model with a zero table equals the plain model in parameters, outputs, loss, gradients, and after one AdamW step). Shown red once by initialising the table to 1 (two tests fail). In the trainer, `train-int` refuses to start if the model bytes with the table stripped differ from the bytes before the table was added, and prints that hash (`init_sha256_without_context_rows`); it must equal the hash printed by the same build without the flag at the same seed.
   **Identity with bet 3's build** (on the pod, before any full run): `NOCTX=1 podrun.sh id-noctx 20261128 2000000 1 0` must give the final model sha256 `a7d1517618ba3c98e7b5d4a77a36233571f9d69cb18bce4a4a9146912a2908ba`, which claude-505 PROTOCOL §6a records for its 2M-token `sk16` run on both builds and both cards. So with the flag off this trainer trains bet 3's bits.
   **Stage plan.** Each full run's `dialogues_in_stage`, `supervised_targets` and `tokens_seen` per stage must equal bet 3's `sk16` report of the same seed.
2. **Same rows everywhere.** Crate tests: `prepared_and_reference_steps_agree_and_the_table_is_live` (reference step, prepared serving, a start token inside the stream, `reset`), `chunked_training_reads_across_the_chunk_boundary` (two chunks with the stream's rows give exactly the one-pass loss; rows recomputed per chunk give a different loss, asserted in the same test). In the trainer the engine keeps one history per stream beside its carry; `finite --ctx-negative-chunk-reset` makes the CPU side forget at each chunk and must show diffs in every context-row case and in no other.
3. **CPU against CUDA.** `finite` gains three cases: `…_ctxrows` (d32, three carried chunks, start tokens at a chunk start and inside a chunk, 4x end-token weight), `…_ctxrows_allmax` (d256, every table entry ±32767, so all six rows of every position are at the extremes) and `…_ctxrows_arm_shape` (d1024, 8 x 16 PKM). Each runs under both carry-band codes and both vocabulary tables and compares loss, every gradient including the table's, carried state, weights and both AdamW moments after each step, then the reloaded model's evaluation masses and greedy tokens against the reference step and the prepared session. Each prints a liveness line (the loss with a zero table must differ, and table entries must take gradient). Zero diffs required.
4. **Throwaway** (on the pod): `podrun.sh throwaway 20261128 20000000 1 0`, at least 200 steps. Required: no kernel error, a falling window loss, a non-zero table in the saved model, `givens_table_stale=0`. Its tokens per second and peak memory give the cost projection, reported to the coordinator before the full runs. The throwaway model is scored by nothing and is deleted.
5. **Fresh-context code review** of the crate diff and `trainer/DIFF.txt`, findings and fixes listed in REPORT.
6. **Float scan** of the new cubin with the trainer's PTX/SASS scan, as claude-485: zero float instructions.
7. **Scorer regression:** the rebuilt scorer must reproduce, bit for bit, the stored masses tape of a model without the table (`z0` of claude-506).

Evidence files: `evidence/` in this folder.

## 5. Runs, scoring and what is reported
- Arm X: three runs, seeds `20261128`, `20261205`, `20261206`, each once; a crashed run is rerun once with the same seed. One GPU per run, in parallel where GPUs are free (Casey, 5 Dec 21:07Z, via the coordinator). The card may differ between seeds; claude-505 §6a shows the trained bits do not depend on the card.
- Scoring on Wick CPU (4 pinned cores, nice 10), per final model, exactly as claude-505 §5: `scale` on the last 64 records of the R* TRAIN slice picks k before any DEV-tune number, `v4` at that k and at k = 0, `tally` on DEV-tune all and novel with the bootstrap (1,000 resamples, splitmix64 seed 4390). Pre-gate: floor under 1 per mille and exact 2^48 unit, else "no result" for that seed. The paired bands of D2 and D3 against the S250 order-2 and order-3 tapes come from the same `tally`.
- Controls: bet 3's `sk16` and `sk64` tapes at the same seeds from `/mnt/plexpool/uor-r4-archive/c505/`, by sha256 from claude-505's REPORT. If an `sk64` tape is missing when X is read, branch "(1) only, (2) pending" as the ORDER says.
- Beside the decision table: the share c of the third token's value per seed and mean, all and novel; stage-1 snapshot scores (under-training); D2 on claude-506's bin of targets whose two-token context is absent from S250; bet 3's clean records; training tokens per second; `bench-cpu` decode tokens per second on Wick with claude-505's flags, beside the `sk16` control's; parameters and bytes read per token (six rows of 30 `i16` = 360 bytes beside the embedding row); the share of table rows that are non-zero after training.
- **Collision fraction** (ORDER, last rival): per length n, the fraction of DEV-tune input positions with an admitted window whose two rows are both also the rows (same probe) of some S250 window of the same length that is more frequent in S250. Counted by a small integer tool in this folder over S250 and DEV-tune token files on Wick; nothing is tuned on it.
- **Reply form** (asked by the chief architect's red team, 6 Dec 03:02Z; reported only): the look-back read of claude-454 also entered at the input, and that model lost its answer sentence. So REPORT shows the trainer's own free-run and M2 evaluation counts for each X run beside bet 3's `sk16` run of the same seed, and eight fixed prompts answered through the ordinary client by the seed-20261128 X model and the `sk16` control, printed in full.
- One seed's final model (20261128) stays on Wick under `/mnt/plexpool/uor-r4-archive/c508/` with its sha256 in REPORT, for the serving measurement and follow-up units of `docs/program/TRUNK-PLAN.md`.

## 6. Build and scripts
- `podrun.sh` sha256 `d91c53b22fbcbe604add2478e3f9bce305dd91a52c51f2a5fe5b43a79b4dc36b`.
- Wick build (parity, float scan, scorer regression): hashes in `evidence/build.txt`.
- Pod build (binary and cubin sha256, nvcc, tests, `finite` on the pod's card): added below as amendment 6a before the first full run.

### 6a. Pod build (amendment, written 6 Dec before any full run)
- Pod: Vast `vast-64344753`, 2 x NVIDIA GeForce RTX 5090 (driver 595.99.02), offer 58237350, Quebec CA, $1.775/h; record in `evidence/pod.txt`.
- Source: PR branch at `a1ba32219` (includes `ec4f0259d`); trainer built with `UOR_NVCC_ARCH=compute_120 CUDA_DISABLE_PTX_JIT=1 cargo build --release --locked --features cuda`, nvcc 12.8.93.
- Installed as `$W/bin/butterfly-v4`, sha256 `950eb449f57f2685c44149f7953dd456fe0bd95595f6efbc9a5e21e46735a533`; cubin `butterfly_kernels_v4.sm_120.cubin` sha256 `06d1bb3d588d76d66f1b67397f8938c8a66c344f38b6d509b2139c3fe5a5be63`.
- `cargo test --release --locked --features cuda`: 44 passed, 0 failed.
- Inputs on the pod match the pins in section 3 (sha256 checked after copy; no dev-test file was copied).
- `finite` on the pod's card: PASSED, 0 diffs in every case; 12 context-row liveness lines (5760 table entries take gradient). `finite --ctx-negative-chunk-reset`: PASSED, 36,740,675 diffs, all in context-row cases (same count as on Wick). Outputs in `evidence/pod/`.

### 6b. One-line trainer fix found by the throwaway (amendment, written 6 Dec before any full run)
- The first throwaway (`throwaway`, 20M tokens, GPU 1) trained and saved stage 1 (sha256 `3e61d712b61bb13b455ac792ecdcf98165296dd493a1aaebb8383dddecbfdb59`) and then crashed in the post-run replay-fixture step (rc=101, "context-row moments are not shaped for the table", left 0, right 23592960): `src/main.rs` built the cold-reload engine with `ButterflyV4AdamState::zeros(cold_model.cfg)`. No report json or replay fixture was written.
- Fix, commit `92e7c8ee9`: `zeros_for(&cold_model)`. It touches only the post-training replay path. No kernel, no training step and no model bit changed: the cubin sha256 is unchanged (`06d1bb3d588d76d66f1b67397f8938c8a66c344f38b6d509b2139c3fe5a5be63`). A model without the table gets the same empty moments from `zeros_for` as from `zeros`.
- Pod source: `a1ba32219` plus that one line (`src/main.rs` sha256 `b37d10b5b9502b7d4f151341a29a5615298c9996658a9f85e50b51a0c57f5bcc`). New binary `$W/bin/butterfly-v4` sha256 `543cfdfd2234c3d8ee240af5f31538c71643ec6c7c5206ee3295fd7436ec3097` (the 6a binary is kept as `bin/butterfly-v4.6a`, `950eb449…`).
- Checks on the 6b binary: identity run (`id-noctx-6b`, `NOCTX=1 ... 2000000 1 0`) final model sha256 `a7d1517618ba3c98e7b5d4a77a36233571f9d69cb18bce4a4a9146912a2908ba`, equal to the pin (also from the 6a binary, `id-noctx`). Throwaway re-run (`throwaway2`, same command) finished rc=0 with report and replay fixture: win_loss_q15 1,110,159 at step 100 to 382,196 at step 227; givens_table_stale=0; supervised targets 19,743,761; table entries non-zero in the saved model 23,442,116 of 23,592,960; 38.5k tokens/s on one 5090; peak GPU 9,620 MiB; no refusal. The coordinator accepted the fix (6 Dec 05:16Z).
- `init_sha256_without_context_rows` is data-dependent: at 2M tokens (`diag-ctx2m`, ctx on) it is `430cef69…`, equal to `id-noctx`'s; at 20M tokens it is `971703c0…` (the vocab table is built from the slice, params differ). The equality check therefore holds at matched data only.
- Full runs use the 6b binary. Run logs and reports of the checks above: `evidence/pod/runs/`.

## 7. Side arm S (reported only, seed 20261128)
Built on its own branch after arm X's pod build is frozen; nothing of S is in the binary that trains or scores X. Same table, budget, slice and command; the flag is `--context-rows-state`. Row slot i = (n − 2)·2 + p reads row `(n − 2)·2^18 + bits`, where bit k of `bits` is 1 when coordinate c(i, k) of the first layer's carry, as it stands when the position starts (after the previous position; zero at a record's first position), is greater than zero. The coordinates are the first 18 distinct values of `splitmix64(seed(n, p) XOR (0x50000 + j)) mod 1024` for j = 0, 1, 2, …:

| n | p | c(i, 0..17) |
|---|---|---|
| 2 | 0 | 248, 573, 991, 786, 476, 901, 731, 156, 223, 925, 1020, 518, 953, 820, 9, 935, 368, 37 |
| 2 | 1 | 507, 126, 104, 497, 230, 960, 255, 807, 6, 552, 529, 925, 970, 644, 813, 76, 406, 969 |
| 3 | 0 | 36, 369, 902, 842, 888, 611, 188, 801, 934, 625, 847, 166, 148, 117, 545, 448, 759, 852 |
| 3 | 1 | 118, 645, 92, 211, 36, 676, 532, 493, 877, 96, 977, 392, 627, 102, 159, 1021, 194, 125 |
| 4 | 0 | 38, 715, 127, 209, 147, 1005, 447, 489, 69, 472, 595, 351, 189, 530, 78, 266, 754, 390 |
| 4 | 1 | 483, 847, 784, 312, 638, 555, 378, 267, 957, 107, 207, 53, 796, 759, 385, 206, 291, 499 |

In S the three "lengths" are only three blocks with different coordinates; all six rows are read at every position. No gradient goes to the address. S passes the same parity gate (its own cases) before it trains, or it is recorded as "not run". It enters no decision.

Build notes for S (6 Dec 04:50Z, before any S run), code at `edd634682` on branch `claude/context-rows-state-arm`:
- The coordinate is taken `mod dim` (the kernel uses `& (dim - 1)`, `dim` a power of two), which is the table above at `dim` 1024 and lets the small parity shapes run. A crate test pins the first and last rows of the table.
- The model carries the choice in block flag bit 7 (needs bit 6); the table, its slice in the optimizer and its place in the file are unchanged.
- In the kernels the rows of a position are computed by one thread from the first layer's carry before the add and written to the row buffer; the backward fold reads them from there.
- Parity cases `v4_d32_l2_reglu2_h4sk4_hb64_carry_bos_eos4x_ctxstate` and `v4_d1024_l2_reglu4_h8sk16_hb64_carry_ctxstate_arm_shape`, each with the liveness check. Negative gate for S: the CPU side addresses the table by token windows while the engine uses the carry; both cases must then show diffs.
- S is built into a second binary on the pod (`$W/bin-s`); arm X's binary is not rebuilt. S's parity, negative gate and scan run on the pod's card.

## 8. Deviations from the ORDER, disclosed
- **Optimizer slices.** The ORDER says "one optimiser slice". On the GPU the table is cut into 48 consecutive slices of 2^14 rows so the update kernel gives it 48 blocks instead of one. The rounding key of entry i is `step_seed XOR (cursor + i)` and the slices' cursors are consecutive, so this is the same update as one slice; the CPU reference uses one slice, and the parity gate compares weights and moments after every step.
- **Clamp.** The ORDER says the summed input "is clamped exactly as that sum is today". Today that sum is not clamped (a plain 32-bit add before the transform), and the rows are added the same way.
- **Trainer tests.** One host test path in the copied trainer (`gate0.rs`, the claude-457 passages file) is repointed to the original folder; no test is changed otherwise.

## 9. Cost and stops
Bet 3 measures the E10 build at 14,939 (RTX 4090) and 39,385 (RTX 5090) training tokens per second for `sk16`. The table adds six row reads and folds per token and 23.6M entries to the per-step gradient clear, update and Givens-table refresh; the throwaway measures the real rate. Expected: 2.5 to 6 hours per run on a 5090, **$10 to $25** for X and S together, against the ORDER's $50 stop. A completion watcher follows every run and destroys the pod; leases lapse on their own if a queue dies. I stop and ask the coordinator if the projection after the throwaway passes $50.

## 10. Code review (6 Dec 03:10Z, fresh context, crate diff and trainer DIFF at `33dc3e26a`)
Verdict PASS, four low notes. (1) GPU table slices marked lazy-sparse: checked, the host ANDs the slice flag with the run's `sparse_skip` (`apply_adamw_step`), as the CPU does. (2, 3) A failed batch or step leaves a row history one call ahead of the carry: both errors end the run in the trainer and the scorer, so nothing continues from that state; not changed. (4) No parity case covers the table with trunk attention or the read: `train-int` now refuses `--context-rows` with `--attn-layers` or `--exit-head`. The reviewer's three unchecked items were checked by me: the kernel's `splitmix64` has the crate's constants; the sparse flag as in (1); consecutive training chunks overlap by one token (`off = k * seq_len`, stride `seq_len + 1`).
