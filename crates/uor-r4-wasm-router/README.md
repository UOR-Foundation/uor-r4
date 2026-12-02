# uor-r4-wasm-router

The WebAssembly-facing router facade: it exposes the geometric router and its chat and parity paths
to the browser worker and the Studio, over the same integer engine the native router uses.

## What it does

- Compiles the router and its geometric decoder/mixer to `wasm32`.
- Carries the chat path used by the browser client.
- Runs the cross-surface parity checks that compare the WASM surface with the native one.

## Build and test

```sh
cargo check --locked -p uor-r4-wasm-router
cargo test  --locked -p uor-r4-wasm-router
```

A WASM build is exercised by the `wasm-pack build (dashboard facade, deploy.yml parity)` required
check on `main`; the browser worker itself is in
[`web/studio`](../../web/studio/README.md).

## Where it sits

The integer runtime it wraps is [`uor-r4-integer`](../uor-r4-integer/README.md); the native router is
[`uor-r4-router`](../uor-r4-router/README.md). The Studio's current model is the M1 discrete pair,
not the backend ternary core — see the [research journal](../../docs/research/JOURNAL.md).
