# [codex] Original address displacement fit

The reader retains every eligible candidate site from the ordinary original
passage walk. For each query start and matching passage start, compare
consecutive exact token IDs within each segment. Ignore left-extendable
matches as anchors. Rank the remaining spans first by descending length,
then by ascending number of exact appearances of that span in the passage.
The ends of all equally ranked spans form the signed displacement origins.
The row diagnostic retains their original token indices.

The only learned word is an integer displacement. For a candidate at
original index `i`, origin `a` and learned displacement `d`, the score is
the largest `-|i-a-d|` across retained origins. Without origins, every
candidate receives the same floor. Equal leading scores produce an absent
source action. The byte range, token ID and segment are copied from the exact
winning site only after the blind score is complete.

CUDA enumerates every integer displacement from −64 through +64 on the
explicit TRAIN subset. Each target competes against its paired foil and
the highest-scoring third site. The selected displacement maximizes strict
TRAIN wins, then total signed margin, then minimizes absolute displacement,
then minimizes signed displacement. The exchanged arm interchanges target
and foil in the same passages and otherwise runs the identical fit. The
no-update arm reads offset zero. TRAIN oracle flags record whether any grid
point could choose that row's correct site or paired foil strictly. These
flags are a capability ceiling for this scorer, independent of the single
shared offset.

`learner.cu` defines one typed scorer used by both CUDA kernels and the
portable C++ replay. The CUDA fit grid, oracle bits and the entire raw score
vector per arm can be compared as exact integer records. The Rust program
validates original token ranges and prepares the geometry. A fit packet
contains the two supervised site indices and all candidate coordinates.
A blind scoring packet contains only candidate and origin coordinates with
both label fields set to −1. Artifacts are 12 bytes containing the
`UOR4400A` magic and one signed little-endian i32. Reloading the artifact
recovers the trained word exactly. Retain the source, input, binaries,
grids, diagnostics and artifact hashes beside the run receipts.

The finite control in `controls/geometry.txt` has three synthetic address
walks. Its selected offsets are +2, −3 and 0, and its TRAIN strict-win counts
are 3, 2 and 1 for correct, exchanged and no-update respectively. All three
rows have a separating displacement for both label assignments. Exact
CUDA/portable comparison includes the finite fit grid and complete score
vectors. This instrument is a research reader with portable C++ replay
and no production or WASM integration.

## Command interface

```text
codex-4400-learn prepare-fit blind-train.jsonl grade-train.jsonl train.packet train-anchors.jsonl
codex-4400-learn prepare-score blind.jsonl blind.packet blind-anchors.jsonl
learner-gpu fit train.packet 0
codex-4400-learn seal gpu-grid.txt models
codex-4400-learn offset models/correct.bin
learner-gpu score blind.packet OFFSET
codex-4400-learn emit blind.jsonl scores-correct.txt select-correct.jsonl
```

The fit and score programs print their raw records to standard output.
Repeat score and emit for exchanged and no-update using each saved offset.
On a sealed research run, repeat with `learner-host` and compare the raw
grid and every complete score vector.
