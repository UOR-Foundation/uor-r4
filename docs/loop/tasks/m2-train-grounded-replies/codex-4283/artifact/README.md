# Governing-source D11 pack and rank replay

The packer checks two independent physical fit outputs against a pinned GPU receipt. Their native words and fit summaries must agree. All seven banks retain their slot counts, order and TRAIN origin indices. The four action banks retain every coordinate. The shared integer decoder checks scope coordinates in ±24, action coordinates in ±64 and distinct points within each bank.

Each of the nine output envelopes retains its signed baseline byte length, original nested ACT04 writer bytes, and original D11 parent bytes. The ordinary D11 loader must return the exact fitted native words. Its training hash identifies the packet the fitter consumed. The fit binding also identifies the corresponding annotations, source tape, registered configuration, baseline and physical fit receipt. The packer uses the fitter’s actual seed, 4281.

## Pack on Wick

Use the locked Rust package from the research checkout and pin the built executable before dispatch. The registered configuration is a standard SHA-256 ledger with unique filenames. It binds the predecessor fold manifest and tokenizer, the TRAIN packet, stage receipt, annotations, source tape, baseline, stager, packer, CUDA fitter source and executable, and the FIT and pre-run reviews.

The measured output is under `$r/models`. Use a fresh output directory to reproduce it.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
donor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
base="$donor/fit-physical-v1/models"
codec="$donor/custody-v1/signed/tokenizer.json"
tool="$r/artifact-build-v3/target/release/governing-scope-artifact"
output="$r/models-repack-v1"
config_sha=c85d0f6d9c128f858313602be44e603b7388edce5de4c6200101dff47b735397
gpu_fit_sha=87654793b8d48104cbfcaed792b3167d7ccb33ba7e74b3d77e0bd95a4170b8fd

"$tool" pack "$base" "$codec" "$r/train-v1/baseline.words" \
    "$r/fit-v1/primary.words" "$r/fit-v1/repeat.words" \
    "$r/fit-v1/GPU-FIT.sha256" "$gpu_fit_sha" \
    "$r/config-v1.sha256" "$config_sha" "$output"
(cd "$output" && sha256sum --strict --quiet -c PACK.sha256)
cmp "$output/PACK.sha256" "$r/models/PACK.sha256"
```

The measured manifest has SHA-256 `ec970fe2f0497c4cde43264b62ec6673c410ba7f7e08fcdfdba0168afd1ca98d` and `PACK.sha256` has SHA-256 `08d5b5bf459425fafb20b971503703dead788a263f40b206506fb1548c7ce35f`. The pooled envelope is 120,810,965 bytes and retains its baseline length. The three scope banks changed 21, 21 and 2 existing slots respectively.

## Replay the stock-bound reference

After FIT and stock binding, use the independently recorded `REFERENCE_SHA256`. The command requires 256 unique fresh cases in pooled fold 8. It loads the actual D11 and binding in each manifest. The physical query wire, selection words and signed gold-rank diagnostics reuse the predecessor’s typed exporter directly.

```sh
ref="$r/held/primary/panel-v1/fresh/reference.json"
baseline_manifest=6d524590e401fa34c7952cdbcf29874c04126de4fd69037a75f7afa2f75667df
candidate_manifest=ec970fe2f0497c4cde43264b62ec6673c410ba7f7e08fcdfdba0168afd1ca98d
"$tool" replay "$base" "$codec" "$base" "$baseline_manifest" \
    "$ref" "$REFERENCE_SHA256" "$r/replay-baseline-v1"
"$tool" replay "$base" "$codec" "$r/models" "$candidate_manifest" \
    "$ref" "$REFERENCE_SHA256" "$r/replay-candidate-v1"
cmp "$r/replay-baseline-v1/queries.bin" "$r/replay-candidate-v1/queries.bin"
```

Under the registered Wick device wrapper, run the pinned SM89 executable `$donor/build/fit-v1/bound-device-aot` with `rank FIT_WORDS queries.bin DEVICE_WORDS`. Use `train-v1/baseline.words` for the baseline and `fit-v1/primary.words` for the candidate. Compare each output with its own `rust.words` using `cmp`. Each stream contains 29 little-endian words for each of four diagnostic modes on all 256 cases. The stream covers native selections and occurrence addresses. The ordinary writer and emitted token traces have their own receipts.
