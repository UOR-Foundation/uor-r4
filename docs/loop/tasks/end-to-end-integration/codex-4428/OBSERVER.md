# Replaying the first reply decision

[codex] The four rows per checkpoint use the public codex-4427 job histories, in the order b1, b2, a1, a2. The observer accepts the original fifteen-row fixture only at SHA-256 `4273d3cbd5008c7e2dd051c0047bdd3f9076108f340a2af56265f8b8ef9c65b2`. It reads only four named cold traces from the supplied directory.

## Build

From the repo containing this task and the four-head source commit, use a fresh scratch directory. The example uses the native-vector crate as shipped and its existing development dependencies. This build used Rust/Cargo 1.97.1 on Apple Silicon. `cargo build` initially reduces the full repository lockfile to the extracted crate's dependencies. On the reference run the reduced lock SHA-256 was `d72d6f65a7bdc75a479eecfc769fd83ca1d89741a2fcb7c9294efe48baae8f01`. Subsequent builds can add `--locked`. Use `--offline` when the pinned dependencies are cached.

```sh
source_commit=db7a7ed0577db6ea13c0e3d3de358cf72941de02
task=docs/loop/tasks/end-to-end-integration/codex-4428
build_dir=$(mktemp -d)
git archive "$source_commit" crates/uor-r4-native-vector | tar -x -C "$build_dir"
git show "$source_commit:Cargo.lock" > "$build_dir/Cargo.lock"
printf '%s\n' '[workspace]' 'members = ["crates/uor-r4-native-vector"]' 'resolver = "2"' > "$build_dir/Cargo.toml"
example_dir="$build_dir/crates/uor-r4-native-vector/examples"
mkdir -p "$example_dir"
cp "$task/observer.rs" "$example_dir/reply_transfer_observer.rs"
cargo build --release --manifest-path "$build_dir/Cargo.toml" -p uor-r4-native-vector --example reply_transfer_observer
```

## Run

Set `model`, `checkpoint_sha`, and `cold_dir` to the receipted model, its expected digest and the matching ordinary-client trace directory. Use the routine below for each checkpoint. See the unit's comparison receipts for the conversation capture. Each cold file must be named `<published-id>.trace.json`. A successful command produces exactly four JSON lines. Compare the whole output to the corresponding committed `read-*.jsonl`; the retained cold-trace digest also binds byte serialization.

```sh
"$build_dir/target/release/examples/reply_transfer_observer" \
    "$model" "$checkpoint_sha" "$task/../codex-4427/conversations.jsonl" "$cold_dir" \
    > "$build_dir/read.jsonl"
```

## Reading one row

- The observer feeds the complete zero-indexed client prefix into the ordinary prepared integer greedy step. A parallel native reference session must return the same token at every prefill step. Immediately after the final prefix token, it reads the prepared session's existing cache and the native reference step's already-computed output scores. Its separate continuation must then reproduce every cold emitted ID, including EOS if present, and the stop reason at cap 48.
- Each memory entry associates the preceding key with the token observed at `prefix_position` (the native `entry_step`). The observer checks each stored token against that exact position. For b1/a1 the first job token is 261, for b2/a2 it is 1339. Each comes from position 11. Token 1399 begins the previously observed “Okay.” reply. Every visible occurrence of those tracked token IDs and of the actual winner receives a separate rank and weight. Ties in raw key scores retain the earlier entry. A rank applies to the source key, not the output vocabulary.
- Each head supplies its actual top-eight entries, scores, support weights, cursor, pre-clamp gate and effective gate. Native `kv_score`, `kv_top_k` and `kv_sparsemax` must reproduce the full recorded selection. A nonempty cursor supplies the pointer votes. Otherwise the selected entries supply them. The observer checks effective slot IDs, order, weights and gates against `last_copy_votes`, then groups by token without losing the individual address records. The native value residual continues to read the fresh selection independently of the pointer's cursor.
- A Q15 weight of 32,768 is one. The token-Q30 field sums each effective vote times that head's gate before the native output node's final rounding. The job, “Okay” and emitted token nodes separately show native per-head cell copy totals, mixed coarse scores and per-head fine copy totals and mixed fine scores when the model actually visited the cell. A null fine field means the cell lost at the coarse decision. The output scores include the learned head and copy terms. The ordinary step exposes their mixed scores and the copy votes; it exposes no separate unmixed generation score.
- These are passive first-decision observations on four histories. They locate where information appears or disappears in the observed copy path. They do not measure the effect of an intervention on the resulting answer.
