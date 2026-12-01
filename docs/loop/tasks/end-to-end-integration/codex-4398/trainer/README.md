# Native full-reply fit

This trainer reuses the 4395 CUDA backend, release build and physical finite oracle. The fit retains the stock integer HB64 objective with an EOS shift of 2, integer AdamW with zero starting moments, the absolute-step rounding seed derived from 4390, and the native checkpoint serialization. The 4395 frozen checkpoint is the common parent. Training changes only the weights and moments of the two fit arms. The frozen arm is a byte-for-byte checkpoint control.

The plan accepts the exact SHA-256 of the independently authenticated fit roster. It validates 16 consecutive pair IDs (0–15), 32 consecutive row IDs (0–31), distinct histories and opening IDs within each pair, vocabulary bounds and one final EOS per answer. It requires both single-token and longer answers. The development roster is outside these pair and row ranges. The plan serializes checkpoint and roster hashes and binds them to the full schedule. Both fit arms consume four passes through the same pair order with 64 identical absolute-step keys. Each lane keeps its own prefix. The exchanged arm swaps the entire target sequence, including EOS, with the other lane.

Each arm transfers 139,008 mask bytes, 278,016 token bytes and 512 length bytes across 64 two-lane updates. Unequal reply lengths can move the active bits between lanes. Per-arm batch digests bind the actual buffer bytes including lengths and padding. The completed fit must match both plan digests and the planned support and EOS counts. Target histograms must agree across arms.

On Wick, set `R=/mnt/plexpool/uor-r4-corpus/runs/codex-4398-fit.WLhbTp7V`. The following checks and plan generation run without CUDA calls.

```sh
P=/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/fit/frozen/model.uorbfy04
B="$R/trainer/v4-full-reply-train"
F="$R/panel/fit-roster.json"
(cd "$R/trainer-source" && sha256sum --strict -c "$R/trainer/source.sha256")
(cd "$R" && sha256sum --strict -c trainer/executable-and-cubin.sha256)
"$B" plan "$P" "$F" "$FIT_ROSTER_SHA256"
```

The top session holds the Wick GPU lock and checks that the device is idle before releasing either phase. The build uses the authenticated, archived SM89 cubin from the physical 4395 build. Both phase records use schema `uor-r4.4398-go/1`, lab `codex`, unit `4398`, compute capability `8.9`, the same FIT-FINITE digest, binary and cubin digests, and the selected Wick UUID. The train release adds the plan digest from the plan output and the digest of the sealed finite `COMPLETE.json`. Use empty output paths for both phases.

```sh
export CUDA_VISIBLE_DEVICES="$WICK_GPU_UUID" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
"$B" finite "$R/finite" "$R/finite-go.json" "$FINITE_GO_SHA256"
"$B" train "$P" "$F" "$FIT_ROSTER_SHA256" "$R/finite/COMPLETE.json" \
  "$R/fit" "$R/train-go.json" "$TRAIN_GO_SHA256"
```

The finite result retains the inherited evidence schema `uor-r4.4395-physical-finite/1` inside the new 4398 phase receipt. The synthetic finite oracle requires that a changed later label with identical causal input changes gradients, applied weights and first moments while preserving carry and shift words. The train command validates this receipt before opening its output directory.
