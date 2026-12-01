# [codex] Physical V4 finality fit

The three arms start at the exact 4398 true checkpoint, SHA-256
`2189f4baf2bb03d8ec7f36aff449bfb51606ea3ce81ea0504c687bdc0f876820`,
step 2595. Both fits initialize integer Adam moments to zero and use the same
absolute-step rounding key, HB64 objective, EOS shift of 2, record order and
four passes. Each pair preserves its two complete causal histories and common
opening ID. The exchanged arm swaps complete targets, including natural EOS.
After the final update the native UORBFY04 weights, optimizer fields, carry
and shift are saved at their original integer widths.

A host-only `plan` validates the fit roster and inventories both masked batch
schedules. On Wick, `trainer-source` contains the pinned Rust sources and
`trainer/executable-and-cubin.sha256` pins the release executable and stock
SM89 cubin.

```sh
R=/mnt/plexpool/uor-r4-corpus/runs/codex-4401-finality.wEwkT8oD
P=/mnt/plexpool/uor-r4-corpus/runs/codex-4398-fit.WLhbTp7V/fit/true/model.uorbfy04
B="$R/trainer/v4-finality-train"
"$B" plan "$P" "$FIT_ROSTER" "$FIT_ROSTER_SHA256"
```

Two separate records use schema `uor-r4.4401-go/1`, lab `codex`, unit `4401`,
and mode `finite` or `train`. Both bind the same FIT, plan, executable,
stock cubin and physical device at capability 8.9. The finite record has
null `finite_sha256`. The train record pins the resulting sealed finite
`COMPLETE.json`. Verification precedes creation of the output directories.

```sh
"$R/trainer/release.sh" "$R" finite "$FIT_ROSTER" "$FIT_ROSTER_SHA256" "$FINITE_GO" "$FINITE_GO_SHA256"
"$R/trainer/release.sh" "$R" train "$FIT_ROSTER" "$FIT_ROSTER_SHA256" "$TRAIN_GO" "$TRAIN_GO_SHA256"
```

The physical finite prerequisite runs the stock synthetic gradient and
transition replay, then starts twice from the pinned 4401 parent and the same
pair of causal fit histories ending in the common opening token. Its two
interventions supervise only the terminal next action. Both lanes have EOS
in one intervention and the first descriptor ID in the other. These labels
are kept outside the causal input. The carry and shift must be identical,
and the gradient, weights and both optimizer moments must change.
