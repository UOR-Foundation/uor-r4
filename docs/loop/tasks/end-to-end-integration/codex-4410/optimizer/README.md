# [codex] Native first-step contribution of each source span

[codex] The signed six-slice tape comes from the instrumented reverse pass at each physical input token. For each lane this tool sums the gradients over each full fact span, retaining individual signed words. It applies the stock V4 GPU optimizer independently to the full gradient, each isolated span, and each full gradient after subtracting just that span. All comparisons use the same saved weights, zero moments, epsilon 16, stochastic-rounding seed, native coordinate cursors, per-slice clamps and zero decay. The pooled diagnostic repeats the comparison after summing all lanes, grouping each source by its requested or rival role. The six array entries in each result are key diagonal, key shears, value diagonal, value shears, query diagonal and query shears.

[codex] We check the contiguous native bytes against the typed penultimate layer at build/run time. Diagonals are Q12 with derived rate 256 and shears are Q15 with rate 2048. The finite test feeds identical signed gradients to the compact launch and a stock full-address launch and compares all 18,432 final words. It checks the zero-gradient null independently. In the nearby and delayed physical fixtures, omission of the actual source contribution affects all six slices. A zero supervision mask yields zero changed words.

[codex] Stage the sealed `814b5012eee76def3496ff8a497fef5aa4d53c0e` native crate, vendored cudarc tree and Claude-448 CUDA/backend source. Keep the [4409 fitter build script](../../codex-4409/fitter/build.rs) at its repository-relative path. Set the three pinned `PKM_V4_STOCK_*` inputs as described in [the predecessor setup](../../codex-4409/fitter/README.md). Build with:

```sh
cargo build --locked --offline --release --features cuda --manifest-path "$unit/optimizer/Cargo.toml"
```

[codex] The [registered dispatcher](../run-wick.sh) holds the exclusive Wick device throughout. The finite CLI accepts `finite PARENT`; the research CLI accepts `analyze PARENT PROBES_JSONL TRACE_DIR` and writes its JSON result on stdout. These are counterfactual optimizer steps; the original checkpoint stays on disk. This diagnostic measures local trainability for one step and cannot establish ordinary answer quality.
