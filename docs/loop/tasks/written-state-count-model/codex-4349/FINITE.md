# Finite replay

The Wick result was collected from the checked source on Rust 1.97.1, in an isolated directory on ZFS. It used synthetic unit data and no GPU. Run from the repository root.

```sh
CARGO_INCREMENTAL=0 cargo test --offline --locked --release -p uor-r4-integer \
  --features p1-count-serving --test discrete_p4_serving -- --nocapture
cargo test --offline --locked -p uor-r4-integer --features p1-count-serving \
  --lib native_occurrence::lexical::tests
```

[Ordered-window finite check](ORDERED-CONTROL.md) · [Frozen codebook verification](P4-ROOTS.md). For the scientific fit, real P4 priors and original reference IDs must come from a preregistered GPU path. The checked finite executable used the synthetic fixture's ordinary CLI and preserved the baseline priors separately from the signed election. The production checkpoint was opened only by the codebook census.
