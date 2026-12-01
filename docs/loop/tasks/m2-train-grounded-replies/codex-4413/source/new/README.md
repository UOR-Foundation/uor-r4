# UOR-R4 #73 real K/V source recovery v1

Versioned source-only archive for the prospective two-article natural TRAIN unit. It carries four substages. There are no compiled artifacts, dependency bundles, model weights, corpus, grade files, live GO or FIT. Existing #226 and 4411 signed objects, the repository and upstream sources are simply referenced by content pin.

| Lane | Original stage and manifest SHA-256 |
| --- | --- |
| Physical omission qualifier | private-kv-omission-aot.VGc3lgec, bea418c2fd34c58969aec97202a743c082354ca7188885bcbcae5f8e680590a0 |
| Real fitter | private-real-kv-fitter-v2.1.FSQonpvR, a2713d5b00fea64365e4367ee39ebc6c3dfc1a878c3a377cf759fff78771dccc |
| 12-history projection and ordinary/free comparison sources | private-kv-ordinary-replay.JKoF8ryQ, 998ffb204e40f1c039e6581d212faf3039cb3595738f154a630435b0a420b195 |
| Five-arm linear readout, including authentic inert descriptive endpoints | private-kv-linear-five-arm-v2.oXAmoa8Z, 1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef |

## Git and recovery

Git commit 814b5012eee76def3496ff8a497fef5aa4d53c0e contains the exact stock files at docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/. The original CUDA source digest is d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181 and CUDA Rust host backend digest is d70083a123196660229b8652b2399ef82832e163cfb4dcf670c25298a34ee201. The stock native Rust V4 blob at crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs is 889b046d44cdedecf7683819a0229aafd5919cdc0bcf40606456c1e35bf32c6e. shared/observer/ contains the exact historical observer and its historical-to-sequential Rust patches. Its predecessor source bundle private-kv-sequential-source.kuh7AL7V.tar.gz (bd13220b17b0dd203469b6813854daf5fc8af26b9a43e51d051582a76b10dd42) reconstructed these patches against that Git blob and built the finite sequential driver successfully. The sequential CUDA generator reproduces the hard-pinned 5563858d… SM89 cubin. The omission patch is applied to the pinned Git-backed stock source and expected to reproduce c650119d… SM89.

Restore on Wick with Linux rustc/cargo 1.93.1 and nvcc 13.1.115 in a new ZFS directory. The script verifies external content before copying and restores dependencies from exact retained private sources. Builds are offline and use a fresh output tree. The commands run host tests and static audits only.

    sha256sum --strict -c bundle-members.sha256
    ./restore-build.sh /mnt/plexpool/uor-r4-corpus/runs/NEW-PRIVATE-DIRECTORY

The qualifier uses native and cudarc sources verified under driver-upstream.sha256, plus the existing stock and historical observer SM89 binaries pinned there. The fitter reuses its own exact crates/cudarc/vendor source closure. The 12-history projection reuses its exact vendor digest. The original ordinary and self-fed CUDA tool source is the 4406 audit-source standalone workspace, with its exact authenticated main.rs, device.rs, Cargo files included here, and its native/tokenizer/cudarc dependencies at that private source root. The ordinary uor-chat implementation remains pinned by ordinary/uor-chat-source.sha256 against the 4404 client-source workspace. To rebuild that external full CLI separately use the retained workspace without changing it:

    CARGO_TARGET_DIR=/mnt/plexpool/uor-r4-corpus/runs/NEW-PRIVATE-DIRECTORY/chat-target \
      cargo build --offline --locked --release -p uor-r4-integer --bin uor-chat \
      --no-default-features --features butterfly-v4-client \
      --manifest-path /mnt/plexpool/uor-r4-corpus/runs/codex-4404-carry-question.lZ8zI7Zr/client-source/Cargo.toml

Existing 4411 ordinary tool and tokenizer binary/path pins are in ordinary/native-pins.json. Any binary rebuilt at another absolute path needs a newly reviewed runtime release or restoration-specific pin. The restored script sources still refer to the precise original stages by design. The bundle does not authorize relative substitution in a reviewed launch.

## Inputs and separate registration

The prospective natural input is the already-open TRAIN-only two-article packet under /mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj/packet-stage-v1/packet, manifest da32842570930d568c26a83349baf61d96001840583041dd0adbb3de722f95a5. The authenticated fitter source names its candidate input SHA 971820aa634ca3bb97858ecdd39ec10881e51dc7a9704f2952cb9951fd4a0cbd, the tokenizer SHA a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377, and saved 4408 crossed parent SHA 0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b. Those real inputs stay in their existing private sources. No held input is part of this unit or archive. The actual successful #226 sequential finite run and original GO/FIT remain external exact references in linear/finite-pin.json.

The later #73 registration/dispatch/grade wrapper is independently versioned by panel4410. Its prospective staging root at packaging was private-73-real-kv-registration.p8g8TjBw. A final wrapper and authorization must be pinned there or in its own successor release. It is not included here. The remaining release inputs are a successful separately approved physical omission run, real natural fit and ordinary comparison authorizations, and exact resulting checkpoint/replay seals. Restoration validates availability and native build identity, without supplying any such authority.
