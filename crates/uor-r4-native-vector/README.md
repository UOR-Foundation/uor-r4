# uor-r4-native-vector

Dependency-free native **Q31** geometric state shared by training and serving: the representation,
the operators, and the replay fixtures behind decision D85.

The point of this crate is that training and serving hold the **same** state in the **same**
representation, with the same typed operators and bit-identical replay. Float master weights plus a
float-to-integer export become reference work instead of the main path.

## What is established

- A Q31 vector state trains on CUDA and the CPU and CUDA copies are equal after every step, in the
  64-step contract test ([codex-5](../../docs/loop/tasks/native-space-state-contract/codex-5/REPORT.md)).
- The integer crate restores that trained state with no numerical conversion and runs the same
  transition; the restored state matches as raw words.
- The discrete path's CUDA training, CPU training and integer serving agree on the same fixture
  bytes, on two fixtures ([claude-372](../../docs/loop/tasks/one-model-end-to-end/claude-372/REPORT.md)).

## What it does not establish

A contract test is not language-model training, and this crate makes no token-generation claim on
its own. The current product line still trains float `safetensors` checkpoints; the converter to a
discrete snapshot is the named seam between the tracks
([backend handoff](../../docs/labs/one-model-end-to-end/HANDOFF-BACKEND.md)).

## Build and test

```sh
cargo check --locked -p uor-r4-native-vector
cargo test  --locked -p uor-r4-native-vector
```

The route is described in [PLAN.md](../../PLAN.md#native-space-cycle) and in
[where we're going](../../docs/start/where-were-going.md#the-native-training-and-serving-contract).
