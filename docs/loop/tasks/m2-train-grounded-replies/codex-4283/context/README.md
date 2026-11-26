# Signed clause projection experiment

The [registration](PRE-RUN.md) and [independent fitness review](../SUPPLEMENT-FIT.md) govern a source-only comparison on Wick. The [source patch](signed-clause.patch) applies to a disposable copy of the verified Rust trainer snapshot. It does not change the worktree's shipping query source. The original [TRAIN fixture](../train/README.md) regenerates the alternate packet from the same frozen prompts and starting words. The Rust command in this directory prepares the sealed reserve in either representation and compares their V2 packets.

Use the archive inputs under the Wick run root below. The recorded score with source and input custody is in `context-v2`. Any reproduction uses a new output root.

```bash
R=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
B="$R/context-v2"
P=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
M=docs/loop/tasks/m2-train-grounded-replies/codex-4283
(cd "$R/train-build-v3/source" && sha256sum --strict --quiet -c "$R/train-build-v3/source.sha256")
(cd "$B/train" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$B/reserve-legacy" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$B/reserve-alternate" && sha256sum --strict --quiet -c SHA256SUMS)
sha256sum --strict --quiet -c "$B/SCORE-INPUTS.sha256"
```

Preparation used two copies of `train-build-v3/source`. The patch was applied only to `source`; `source-legacy` retained the original Rust query. Each copy received the study's Rust manifest, lock and source. Under the alternate copy, the original TRAIN command was built with `--locked --offline --release` and staged using the inputs below. The signed roots and declaration signatures are read from the original D11 artifact.

```bash
"$B/target/release/governing-source-train" stage \
  "$P/fit-physical-v1/models/fold-8/ordered-all.d11" \
  "$P/custody-v1/signed/tokenizer.json" \
  "$P/fit-physical-v1/primary.words" NEW_DIR
```

The finite fixture uses the same copied crates. The integer crate has a standalone workspace declaration in the test copy because the sealed TRAIN source archive covers the serving crates and lacks unrelated workspace members. Both signed-clause tests pass. The first compile receipts with missing workspace members are retained separately in `context-v1` and `context-v2`.

The [staging command](stage-wick.sh) prepares the reserve twice, checks the ordered proposals and legacy near blocks word for word, and compares recorded original token addresses case by case. The address sidecar contains exact byte and token offsets and tuple ordinals without dialogue text. The [scored command](score-wick.sh) checks the independent review and inputs, uses the existing Wick GPU lease, and runs the unchanged SM89 fitter twice. The existing independent physical census reads the V2 packet's integer words and ranks every original proposal. All-TRAIN fold 8 supplies both reserve arms. The reserve report resolves the physical winner ordinals back to the original offsets.

The post-hoc [coverage program](coverage/src/diagnosis.rs) uses the sealed D11, tokenizer, reserve and both V2 packets. It independently reconstructs relative token placements and transports the exact packed roots using the native signed-axis table. It verifies the earlier candidates' projected words against both packets before counting overlap with the original governing spans. The scorer outputs are unnecessary for this comparison. The numerical outputs and inputs are sealed separately in `context-v2/coverage-v3`. [Results](READOUT.md)
