# Restore the 4414 GPU backend source

This archive restores the build source of private-4414-p4-backend.SZJ0evh6. Its source seal is source-closure.sha256. A separate backend-members.sha256 records the successful pinned host binary, objects, tests and scan set.

From a fresh directory on Wick, set BUNDLE to this source archive directory and run:

    tar --zstd -xf "$BUNDLE/source.tar.zst"
    sha256sum -c --strict --quiet "$BUNDLE/source-closure.sha256"
    mkdir objects
    pinned=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-lexical-transfer/portable/device
    cp "$pinned"/{p4,lexical}.sm_89.cubin objects/
    cp /mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4353-nvcc.ezYHqI1u/out/lexical-bfs.bin objects/
    rg '  objects/' "$BUNDLE/backend-members.sha256" | sha256sum -c --strict
    export PATH="$HOME/.rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin:$PATH"
    export CARGO_TARGET_DIR="$PWD/target"
    runner=docs/loop/tasks/written-state-count-model/codex-4353/runner/Cargo.toml
    cargo test --manifest-path "$runner" --locked --offline --release --features cuda
    cargo build --manifest-path "$runner" --locked --offline --release --features cuda

The restored source matches the pinned closure. A rebuild can embed its filesystem path and must receive fresh build/binary/member hashes. The original narrow facade derives from Git 8c1a65448 plus narrow-p4-facade.patch. CUDA .cu/header sources and the original #4353 AOT build entry are preserved. The two cubins and BFS bytes are restored independently from available prior evidence, and the locked crates.io cache and Rust toolchain are Wick prerequisites. No corpus, model weights, observations or reproduction of a research execution is included in this source bundle.
