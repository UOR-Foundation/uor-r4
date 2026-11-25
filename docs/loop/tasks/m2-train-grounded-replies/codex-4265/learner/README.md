# Integer role and action credit

The learner takes the frozen TRAIN teacher’s ordinary prompt IDs and aligned targets. It derives source signatures from the IDs preceding each aligned source in the current user tape. The shared Rust transition checks every source entry, successor and terminating EOS. It freezes the finite candidate inventory before either objective changes a vote.

The CUDA executable reconstructs each ordered instruction key from raw prompt IDs, the parent D11's packed orbit roots and the shared Cl(0,6) signed-axis table. It compares the integer coordinates with the Rust projection before fitting or replay. Each TRAIN case contributes one vote for an equal emitted ID in the first arm. The second arm also requires matching action words, physical address and source period. Both arms use the same rows, starting votes and decision budget. A row ranks by ascending instruction distance, descending votes, ascending physical address and ascending canonical action. Source successors read the previous emitted ID and its original address through the inclusive period before the next learned decision.

Build on Wick using the leased GPU's exact target and use the separate PTX solely for inspection.

```sh
cargo build --release --locked -j 1
nvcc --std=c++17 -O3 -gencode arch=compute_89,code=sm_89 --cudart=shared device.cu -o role-action-device
nvcc --std=c++17 -O3 -arch=sm_89 --ptx device.cu -o role-action-device.ptx
```

```text
role-action-learner prepare PARENT TEACHER NEW_PREP_DIR
role-action-learner finite GPU_EXEC NEW_DIR
role-action-learner train PARENT PREP_DIR GPU_EXEC NEW_TRAIN_DIR
role-action-learner verify TOKEN_D11 JOINT_D11 TOKENIZER TOKEN_ROWS_JSONL JOINT_ROWS_JSONL GPU_EXEC NEW_DIR
```

`prepare` records TRAIN-only projection separation, authenticated sources and both address orders for same-ID rivals. `train` runs finite controls, fits both objectives on-device and reloads the equal-byte D11 artifacts against their exact integer tables. `verify` takes traced ordinary captures from the two saved artifacts. It rebuilds the literal framing from user text and the actual preceding assistant replies, then independently runs the learned decisions and physical cursor on-device through EOS, exhaustion or the 48-token cap. It compares action, emitted ID, address, period, cursor, completed spans, recent IDs, projection distance and votes. An ordinary parent fallback contributes the actual dialogue history and a zero-step learned replay. The CUDA result for that turn covers the learned reader's refusal. Each output directory is created once and retains the request, raw result, projected words and their digests.
