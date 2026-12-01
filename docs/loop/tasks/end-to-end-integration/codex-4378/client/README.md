# Ordinary Butterfly V3 release feature timing

The ordinary `uor-chat --butterfly-v3` path accepts `--release-head-at prefill|release` once when a SHA-256-pinned `--release-head PATH SHA256` is present. Omitting the timing option retains the existing release-time scoring and trace schema.

`prefill` scores the final layer's native carry after the complete ordinary encoded prompt, including its assistant marker, and before the first authenticated copy token receives feedback. The client saves the score, its feature position and the feature digest. It applies the score at the existing release boundary after the complete authenticated first copy, using the native release proposal and source successor authority of that boundary. A denied successor or tied head falls back to native decode. A refused first copy or a first copy that exhausts the output cap makes no release decision.

An explicitly timed trace has `release_action.feature_at` and `release_action.feature`. The latter is null when no release decision occurs. Otherwise it contains the position and SHA-256 of the scored final-layer carry in signed 32-bit little-endian order. The prefill position is the ordinary prefix length. The release feature position is the prefix length plus the first-copy feedback count. `release_action.decision.position` always names the first-copy release boundary, and `release_action.decision.carry_i32le_sha256` binds the feature that was scored.

Build and run the finite ordinary entry-point tests with the repository lockfile and the V3 feature.

```sh
cargo test --offline --locked -p uor-r4-integer --release --features butterfly-v3-client --bin uor-chat
cargo build --offline --locked -p uor-r4-integer --release --features butterfly-v3-client --bin uor-chat
```

The timing fixture runs the same pinned two-layer synthetic checkpoint and pinned head at both capture points. Its final-layer carries differ, giving an authenticated advance at prefill and EOS at release. It also checks same-token wrong-occurrence fallback, ties, source refusal, a copy that exhausts the cap, the legacy trace schema and invalid timing arguments.

All six V3 client tests passed on Wick with Rust 1.97.1. The build used source base `c8ce64fa6` with the client file overlay at SHA-256 `a977e5ddd8b97fc87417c8b6e390580041f0bf929054121ca08638db3a2962d9`. The executable SHA-256 was `020618baf7c631ca982c82125083fc310308b786d815efbb1bdccfa95f94e583`.
