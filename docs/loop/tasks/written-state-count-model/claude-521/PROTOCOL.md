# claude-521 protocol — zero-layer model with context rows at two table sizes [claude]

Written before any GPU check or run. The ORDER (with Amendment 1) holds the runs, the checks and the decision table; this file fixes how they are carried out.

## Code (commit of this file)
- Crate `uor-r4-native-vector`: non-default features `butterfly-context-rows-2p22` and `-2p21` set `CONTEXT_ROWS_BLOCK_BITS` to 22 or 21 (default 18, unchanged). `row_within_block(code, n, p, bits)` is the top `bits` bits of the same hash; `row_of_code` calls it. The state-addressed side arm keeps its own constant (18 bits) and is refused under a size feature (at file load, at training, and `state_rows` returns none). Two new tests: `a_smaller_block_is_the_larger_block_with_neighbouring_rows_merged` (every build; shown red once by taking the low bits in place of the top bits: left 107596, right 148677) and `zero_layer_model_reads_its_context_rows` (zero-layer feature). Five tests are ignored under a size feature, named in Amendment 1.
- `trainer/`: claude-508's trainer, copied, with `DIFF.txt` against it. Changes: the crate's zero-layer control switched on; carry and shift device buffers of at least one element (six allocations, as claude-506 U3); features `rows-2p22`, `rows-2p21`; three zero-layer parity cases (d32 without rows, d32 with rows, d1024 with rows at the run's head shape); `finite --only <text>`; `--context-rows-state` refused under a size feature; `context_row_block_bits` in the run report. The kernel source is byte-identical to claude-508's.
- `scorer/` and `split22/`: manifests only. They build bet 3's claude-500 `q0` source and claude-520's `split` source, unchanged and uncopied, against the crate with the zero-layer control (scorer) and, with a size feature, the larger table.
- `podrun.sh`: claude-508's with `--layers 0` and the work root `/workspace/c521`.

## Builds
Four binaries per size: `butterfly-v4` (trainer, `--features cuda` and `--features cuda,rows-2p22`), `claude521-q0` (default and `rows-2p22`), `claude521-split` (`rows-2p22`; the default-size split is claude-520's own binary, sha256 70295865…), and bet 3's `tally` unchanged. sha256 of each binary and of the kernel source go to `evidence/build.txt`. No binary, tape, token file or model file is committed.

## Checks, in order (ORDER section "Checks", with Amendment 1)
1. Wick CPU, default build: `cargo test -p uor-r4-native-vector --lib` (215 tests: 214 before this unit plus the merge test) and with `--features butterfly-zero-layer-control` (216). Trainer host tests as in claude-508. `replay485` fixture unchanged.
2. Wick CPU, `--features butterfly-zero-layer-control,butterfly-context-rows-2p22`, `--release -- --test-threads=1`: all pass except the five ignored.
3. GPU parity (Wick's GPU if idle, else the pod): default build `finite` over all cases, 0 diffs, and `finite --ctx-negative-chunk-reset` passes (every context-row case shows diffs, no other does; this now includes the two zero-layer row cases and excludes the zero-layer case without rows). `rows-2p22` build: `finite --only _l0_`, 0 diffs, and the negative gate on the same selection. The liveness lines for the zero-layer row cases (loss with the table against loss at zero; table entries taking gradient) are saved.
4. Pod throwaways as in claude-508 (`podrun.sh NAME 20261128 20000000 1 0`, at least 200 steps), Z0 (`NOCTX=1`) and Z22: falling loss; Z22's saved table has non-zero rows; Z22's last-step loss differs from Z0's; the post-run replay passes; peak memory and tokens/s recorded. If Z22 does not fit or is under 20,000 tokens/s, the same throwaway at 2^21.
5. Fresh-context review of the diff (crate, trainer `DIFF.txt`, manifests).
6. Cost notice to the coordinator with the measured tokens/s.

## Runs
One Vast pod, 2 x RTX 5090 class, data from the private store as in claude-508. GPU 0: Z0 then Z18 (default build). GPU 1: Z22 (size build). `podrun.sh NAME 20261128 200000000 2 50000000`, the arguments of claude-508's full runs; Z0 with `NOCTX=1`. Each run's stage plan (dialogues, supervised targets and tokens seen per stage) must equal X's of seed 20261128. A watcher destroys the pod when the three `RUN_DONE` lines and the copy-out are complete, or at $25.

## Scoring (Wick CPU, four idle pinned cores, nice 10)
- k by `scale` on TRAIN records before any DEV-tune number, per model, as in claude-508.
- `claude521-q0` DEV-tune masses tape per model (size build for Z22); `tally` against the S250 one-, two- and three-token table tapes; `paired` Z18 against X (seed 20261128), Z22 against Z18, Z0 against Z18, Z0 against `sk16` seed 20261128 (tape from bet 3's c505/out; if none exists for that seed, against seeds 20261205 and 20261206, said so).
- `claude520-split` (pooled, 2^18 classes) on Z0, Z18, Z22; `claude521-split --features rows-2p22` on Z22. The rule's bins: L3 = n 3, share class under 10%; R15 = n 3, "holds none", slice-count bins 1, 2 to 3 and 4 to 15 summed.
- Costs: parameters, file bytes, peak GPU memory, tokens/s, `bench-cpu` decode tokens/s and model open time for Z18 and Z22.
- Config hash of each run report compared with claude-508's X report after removing `layers`, the row fields and the seedless fields claude-508 removed.

## Stop
As the ORDER. A parity diff, a failed replay, or a liveness line showing no table gradient with zero layers stops the unit before any spend.
