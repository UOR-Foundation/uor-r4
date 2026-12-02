# Native scope fit and physical readback

The fit starts at the nine signed #4278 banks. In each fold only the three scope banks' existing prototype coordinates may move. Each prototype is three 32-word signed i16 projections, with coordinates in `[-24,24]`. The number and order of all 63 banks, their slot counts and origin ordinals, and all four action banks per fold are preserved. The existing D11 reader stores the resulting coordinates directly. The fitted points remain unique within each bank.

## Packet and update

`device fit BASELINE_FIT PAIRS OUT_FIT` takes the predecessor's version 1 fit words and writes the same layout. All packet words are little endian. The separate version 2 TRAIN packet contains a u32 version and pair count. Every pair contains its u32 family and two sides in TAKE, DEFER order. Each side contains a u32 point count and records consisting of a u32 start, a u32 end, and 96 i16 coordinates. A u32 tuple count is followed by ordered records of u32 point indices for affirmed, excluded and referenced, then a u32 gold tuple ordinal. The parser checks bounds, distinct tuple addresses, unique point addresses, at least one rival, complete registered families, and end of file. Equal features at distinct addresses remain separate contenders.

Folds 0–7 remove their entire numbered TRAIN family before producing device inputs and proposal samples. Fold 8 uses all eight TRAIN families. The fold compacts each side to the points referenced by the tuple stream. Pairs with the same native point words, their order of use in ordered tuples, and gold ordinals share one score with integer multiplicity. Distinct tuple indices survive this compression, including feature-equivalent addresses within a prompt. Sampling follows the original filtered TRAIN pair order before compression.

Each tuple score sums the three nearest prototype L1 distances used by `Learned::select_scope`. The margin of a side is the lowest score over its distinct-address rivals minus its gold score. An equal-distance rival yields a tie. The lexicographic objective maximizes strict opposed pairs, then strict sides, then the sum of each side's margin clipped to the integer interval `[-64,64]`. Strict means a positive margin. Tied sides are logged. All coordinates, distances, clipped accumulators and updates use integer words. The largest point distance is 96 × 48 = 4,608. A whole-tuple score fits in u16 and the objective fits in i32.

The fitter uses seed 4281 and two fixed sweeps. Each sweep visits the existing slots in hash order with its slot ordinal as the secondary key. Per slot it draws 12 eligible gold points for that head from the deterministic schedule. Draws are with replacement. It tests each observed point followed by its integer midpoint with the current slot, truncating midpoint coordinates toward zero. It then visits all 96 coordinates with steps `-16, -4, -1, +1, +4, +16`, clamped to the coordinate domain. It skips candidates identical to a current bank member, duplicate whole-point proposals, and repeated clamped values. Every proposal is scored against all eligible pairs with the other prototype coordinates fixed. It commits the first proposal attaining the best strict improvement and leaves the slot in place on an equal objective. Each fold's output logs before, first-sweep and final objectives alongside proposal counts, accepted moves and net changes by bank. A fresh device scan of the stored state must agree with the incremental objective and tie count.

The candidate fit permits 379 slots across nine folds, with per-fold scope counts of 43, 40, 41, 43, 41, 43, 40, 41 and 47. The uncompressed packet has 2,048 pairs and 179,712 tuples. A conservative upper workload for one full fit is 829,440,000 pair comparisons and 72,760,320,000 tuple-score visits, from two sweeps and up to 600 proposals per slot. The device caches point-to-slot distances and the fixed terms of the current tuple scores, and scores each unique eligible pair with its exact integer weight. The small fixture does not establish a reliable wall-time estimate for the full packet. Capture per-attempt time on Wick and retain a watched lease through both fits. Wick incurs no pod spend.

## Wick lease and receipts

Use sibling source directories so the new fitter includes the exact predecessor `device.cu`. The AOT build on Wick used nvcc 13.1.115 and generated sm_89 SASS. `cuobjdump` found no embedded PTX. The finite receipt reported RTX 4090 with driver 595.99.02.

```bash
set -euo pipefail
R=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
P=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
B=$(mktemp -d "$R-device-build.XXXXXXXX")
cp -a "$R/device-build-v1/source" "$B/source"
S="$B/source/codex-4281/fit"
L="$S/device-wick.sh"
AOT="$B/scope-margin-device-aot"
RANK="$P/build/fit-v1/bound-device-aot"
cd "$B"
/usr/local/cuda/bin/nvcc --std=c++17 -O3 --generate-code arch=compute_89,code=sm_89 \
    source/codex-4281/fit/device.cu -o scope-margin-device-aot
"$HOME/.cargo/bin/rustc" --edition 2021 -O source/codex-4281/fit/device-fixture.rs \
    -o scope-margin-fixture
/usr/local/cuda/bin/cuobjdump --list-elf "$AOT"
/usr/local/cuda/bin/cuobjdump --list-ptx "$AOT"
```

The archived build contains the registered executables and their SHA-256 digests. On Wick a build in a new directory produced a different host executable digest and identical complete GPU disassembly. To check the rebuild, compare the SASS and then the actual finite and TRAIN results against their registered bytes. The exact-envelope reproduction uses the archived tool. [Measured artifact recipe](README.md)

```bash
(cd "$R/device-build-v1" && sha256sum --check SHA256SUMS)
/usr/local/cuda/bin/cuobjdump --dump-sass "$AOT" > "$B/rebuilt.sass"
/usr/local/cuda/bin/cuobjdump --dump-sass "$R/device-build-v1/scope-margin-device-aot" > "$B/registered.sass"
cmp "$B/rebuilt.sass" "$B/registered.sass"
X=$(mktemp -d "$R-device-replay.XXXXXXXX")
bash "$L" "$X/finite-lease" bash "$S/device-wick-run.sh" finite \
    "$AOT" "$RANK" "$B/scope-margin-fixture" "$X/finite"
cmp "$X/finite/fit.words" "$R/device-finite-v1/fit.words"
bash "$L" "$X/fit-lease" bash "$S/device-wick-run.sh" fit \
    "$AOT" "$R/train/baseline.words" "$R/train/scope-pairs.bin" "$X/fit"
cmp "$X/fit/primary.words" "$R/device-fit-v1/primary.words"
```

The fit recipe writes `primary.words` and `repeat.words`, requires exact matches for the fit words and the per-fold objective logs, and records `GPU-FIT.sha256`. The baseline input SHA-256 is `af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934`. The TRAIN pair packet SHA-256 is `5c839432291d5c23466221d70f0bc758fe05a424f56ff352dfaa4aae88b4f2c2`. The fitter AOT SHA-256 is `425d6a0a3ad476927904cbaa15d270e844b6185634fa97da14a190494d6c9849`. The original rank AOT SHA-256 is `14f67c5d6e06389b70de0ca2ee267b7cd3e02589a7fd112cc7da8e5108570f05`.

For physical readback, invoke the original `bound-device-aot rank FIT QUERY_PACKET DEVICE_WORDS` under the Wick lease and compare the words with the Rust export. Use the baseline fit words for the baseline arm and `device-fit-v1/primary.words` for the candidate arm. The version 1 query packet emits 116 u32s per prompt across four modes. Status, closest two distances, winning original token ranges and action classes must agree bit for bit. The Rust exporter and ordinary client also compare the corresponding byte ranges on the original user text. A separate physical writer replay checks supported routes, cursor transitions and emitted tokens.

## Finite evidence

The completed `device-finite-lease-v1` took 0.51 seconds, including two toy fits (0.13 and 0.12 seconds), the old physical rank reader and the Rust fixture oracle. The outputs matched at SHA-256 `a0299456a057474080432605c85ff93725a54336a2f6373f3e75a06bc2b15724`. The receipt and inputs/outputs are under `device-finite-lease-v1` and `device-finite-v1`. Each held fold improved from 0/14 to 7/14 both-strict pairs and from −112 to +112 clipped margin, with 14 tied sides preserved. The pooled fold improved from 0/16 to 8/16 both-strict pairs and from −128 to +128 clipped margin, with 16 tied sides preserved. Exactly one of the 96 coordinates in the referenced prototype changed from 0 to +8 in each fold. The oracle verified that a nearer same-admission wrong address lost to the gold address on both opposed sides, equal-feature addresses remained tied and abstained, and reversing the reference features reversed the chosen address. The fitter rejected an identical ordered address tuple repeated in the same row before writing any fit. These are finite controls of the instrument.
