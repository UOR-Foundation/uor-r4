# Physical CUDA replay of ordinary clause-relation turns

The Rust bridge rebuilds each actually issued protocol-2 prompt using the recorded user text and previously emitted IDs. It checks the prompt and the artifact, role-action and tokenizer digests against the ordinary capture. Both a genuine reached turn and its exact returned history are required. The bridge uses the runtime's typed `Reader::clause_candidates` to frame the bounded instruction tape. The packet given to CUDA contains only physical attachment slots and native i16 endpoints. The original UORACT04 prototype tail and unchanged embedded UORACT03 window policy are read from the fitted D11.

The recorded host structure reader supplies the attachment and endpoint projections. CUDA performs the ordered native distances, earliest physical slot selection and strict comparison for both prototypes. A supported tie supplies an abstention to the writer. Only absence of a structural binding calls the original pair bank. A supported target-zero result is an explicit DEFER. The patch introduces this decision before the frozen CUDA writer, which recomputes the whole-instruction and original opening/release windows and executes the same source, cursor, key, release and token transitions.

The bit-exact comparison covers class distances and slots, admitted/deferred routes, authenticated original addresses, release choices, and every learned word and returned token through the reached stop. A signed-parent fallback turn is counted separately. The device checks the learned transition and absence of learned emission, and the captured signed-parent IDs supply the ordinary response and any subsequent literal history. The fallback token generator runs on the ordinary client.

## Restore on Wick

1. Stage this directory and the unchanged predecessor source layout on the Wick ZFS dataset. Apply `window-device.patch` with `patch -o` so the generated `device-relation.cu` sits beside the frozen `codex-4269/bridge/device.cu`. Build with `nvcc -DUOR_INSTRUCTION_DEVICE_NO_FIT -O3 -std=c++17 -gencode arch=compute_89,code=sm_89 --ptxas-options=-v`.
2. Build `clause-replay` with the staged ordinary runtime source using `cargo build --offline --locked --release --manifest-path CARGO_TOML`. Bind `CARGO_TARGET_DIR` to `BUILD/target`. The run recipe uses `BUILD/relation-replay-device` and `BUILD/target/release/clause-replay`.
3. Use `run-wick.sh BUILD MODELS ORDINARY TOKENIZER NEW_OUTPUT` through the established exclusive Wick lease after approval. The script checks the 18 model/capture bindings and each lane's seals, requires one cohort per arm and fold, and checks the returned manifests. The eight held DEV folds use 64 ordinary cases each. Each all-family retention fold uses the same 16 historical cases.

The replay CUDA SHA-256 is `5f631dad681b0e46da563fa56dd5de56ab21ad0ed4b9c2842d4686707fe95982`. The ordinary-readback Rust SHA-256 is `d1d2d7867010342156dce6c019e60457c76160308d137baef657de07a63272d2`. The CUDA binary holds two SM89 images and zero PTX, with an enumerated integer, memory and control opcode set. Its finite checks covered all nine inherited entry/ending combinations and independent relation absence, DEFER, supported tie, ADMIT and earliest-slot probes. The initial build that failed namespace qualification is preserved before the corrected compile receipt.

A preliminary readback on the matched arm's genuine retention capture matched all 32 reached turns from 16 conversations. All 32 turns had no relation binding and zero learned steps. The original signed parent supplied the 347 fallback reply IDs. No turn was unissued. The physical job took 3.28 s wall including artifact reading and protocol reconstruction, of which the device invocation accounted for 290,427 μs. The preliminary receipt is in `relation-replay-smoke-v1` under the unit's Wick run.

## Complete physical readback

All 18 cohorts passed on Wick's physical RTX 4090 (SM89, driver 595.99.02, UUID `GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41`). The 1,056 actual conversations issued 2,112 turns. Every issued turn reached the readback and no requested turn went unissued.

| Attachment | Reached turns | No binding | Supported tie | Explicit DEFER | ADMIT | Learned steps | Release reached | Parent fallback turns |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Matched | 1,056 | 544 | 32 | 224 | 256 | 8,532 | 256 | 800 |
| Displaced | 1,056 | 544 | 128 | 272 | 112 | 3,756 | 112 | 944 |
| Total | 2,112 | 1,088 | 160 | 496 | 368 | 12,288 | 368 | 1,744 |

The matched arm had 14,727 signed-parent reply IDs and the displaced arm had 20,887. The replay checked the transition to the fallback path and reconstructed the next prompt from the original reply IDs when another turn was issued. The two retention arms each replayed 16 conversations and all 32 issued turns. Every retention turn had no clause binding and zero learned steps, with 347 captured signed-parent IDs per arm.

The lease job took 49.16 s wall, 28.62 s user and 15.64 s system CPU time, with a peak RSS of 1,715,320 KiB. The sum of the 18 device invocations was 3.797427 s including process and device setup. This run used no rented compute.

The raw request packets, input clause endpoints, returned rank and transition words, ordinary comparisons and summaries are sealed under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-admission-quartets/relation-replay-v1`. All 319 members of `receipt.sha256` verified. The manifest SHA-256 is `ece94bc5b4a5d5de128a5d1584f41658c29e1bd6604931e417e353495ee95335`. The dispatch and lease records are in the sibling `relation-replay-dispatch-v1` and its recorded `lease-path.txt`.
