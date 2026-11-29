# 4419 physical crossed-mode replay

The new executable accepts only crossed cold replay and a host preflight. It binds the original physical fit to its sealed manifest and authenticates each crossed attachment against the unique same-seed, same-training-mode parent. It checks the complete byte ranges outside header byte 72 and the trailing SHA-256 and decodes both attachments with the stock bound-format validator. It uses the crossed attachment's recorded serving mode for the unchanged 4418 CUDA forward path. The prior 4418 commands, releases, model, tokenizer, three embedded cubins and shared BFS table retain their original identities.

The old fit ran on UUID `673377324b39416013849dd0c4730815`. The proposed 4419 replay binds Wick UUID `7c813ad02151bb1d5efba3340b9a6a41`. The runner checks the historical UUID in the sealed fit and the live Wick UUID against the 4419 GO before loading any model or cubin.

## Exact Wick release inputs

| Member | Value |
|---|---|
| Stage | `/mnt/plexpool/uor-r4-corpus/runs/private-4419-cross-device.4wT218nx` |
| Stage members SHA-256 | `368bca075bb55e28f582ed3b08af87060b1b40ba6a9128806892e531ef408472` |
| Source closure SHA-256 | `413ecd20d43ec3e6e23a7170afad1ed73b4d871ae443906750106e65cecb885e` |
| Runner SHA-256 | `660da53c4799dbc2f7abb6158687aca14fd37770572c47f3182f11f27f909d44` |
| GO | `/mnt/plexpool/uor-r4-corpus/runs/private-4419-cross-device-scope.xwS4zP2E/GO.json` |
| GO SHA-256 | `7ff34e277045382ff87600d9e5e272f0581750d0ece00ad50edc8a8d13e1ebd1` |
| Historical physical fit SHA-256 | `fa9d1caab31f8a203c7c32cebefb02a8c61b978bf99607926d32526cc9db3a11` |
| Historical physical fit members SHA-256 | `e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07` |
| New output root | `/mnt/plexpool/uor-r4-corpus/runs/codex-4419-writer-cross-cold-gpu-wick-4wT218nx` |

From the sealed stage on Wick, a host preflight succeeded in 4.649 s and checked the 16 target-blind prompts and four crossed cells. Eight Rust host tests passed. The new attachment test accepts a correctly resealed mode flip and refuses an unchanged mode, a corrupted trailer, and validly resealed attachments with one changed signed reader or writer word. The host tests use the linked driver library without initializing a CUDA context.

```sh
cd /mnt/plexpool/uor-r4-corpus/runs/private-4419-cross-device.4wT218nx
go=/mnt/plexpool/uor-r4-corpus/runs/private-4419-cross-device-scope.xwS4zP2E/GO.json
go_sha=7ff34e277045382ff87600d9e5e272f0581750d0ece00ad50edc8a8d13e1ebd1
./uor-source-writer-cross-device preflight-crossed-cold "$go" "$go_sha"
```

The physical invocation after the independently reviewed FIT and Wick lease is `./uor-source-writer-cross-device released-crossed-cold "$go" "$go_sha" "$fit" "$fit_sha"`. The FIT schema is `uor-r4.4419-physical-cross-cold-fit/1`, with `verdict` set to `FIT`, a different `reviewer`, and `go_sha256` equal to the exact GO digest. The physical replay emits four cells of sixteen rows, keeps `train_arm` and `serve_mode` separate, and stores `parent_bundle_sha256` in each row. Its causal history is the literal `prefix_ids` followed by preceding `emitted` IDs, authenticated by the per-step little-endian-ID prefix SHA-256. Output uses exclusive files and a new private root with the GO and FIT copied into the output seal.

## Source restoration

Verify the entire 4418 V6 Wick stage with its original `members.sha256` first. In a new private directory copy `crates`, `docs`, `objects`, and `third_party` from that stage. Under `docs/loop/tasks/written-state-count-model/codex-4353/runner`, patch with `patch --batch --fuzz=0 -p1 < crossed-cold.patch` and replace `src/main.rs` with this directory's `main.rs`. Only the two Rust source members change. The existing build script embeds the 4418 P4, source-entry and source-writer cubins and copies the original 256-byte BFS table to Cargo's output directory. A fresh host build uses `cargo test --offline --locked --release --features cuda` and `cargo build --offline --locked --release --features cuda` in the runner directory with its own `CARGO_TARGET_DIR`. A rebuilt stage requires a new manifest and an exact GO for its running executable. The new stage retains the historical fit and packet code as upstream source, but exposes no training entry point and gives the CUDA evaluation calls no targets.
