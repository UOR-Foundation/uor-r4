# Prospective 4415 TRAIN release interface

Authenticate and independently review the exact registered TRAIN ORDER and SHEET, sealed proposed executable, custody of the prior finite PASS, authorized shared paths, frozen configuration and stop rules, source closure, exact common client and separately built collector/grader. The proposed device is Wick RTX 4090 ordinal 0, GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41, with the shared sole lease and zero rental. This document, the host evidence and the finite result confer no TRAIN authority.

The exact inputs are detached canonical private JSON files, each passed alongside its SHA-256. GO has exactly these keys:

- schema = uor-r4.4415-frequency-train-go/1
- scope = two-prior-opened-4414-train-articles-only
- decision = GO
- author and issued_by are nonempty audit identities
- order_sha256 and sheet_sha256 are the exact compiled TRAIN-ORDER.md and TRAIN-SHEET.md digests
- finite_members_sha256 = a8f3cd3f8841a83e4d16297a0cc45aae95ca9b7b608c901a71c9b7e766d0da2e
- baseline_members_sha256 = ff00c9261e823182d67dd445f81739b4f7963de1ef834e667e18e9af44a53f3b
- aot_members_sha256 = e0e03db36bae6cdbb8308e671fcd545aeaa119b0a5b12cce9da678937f5da0d7
- frequency_cubin_sha256 = 10f502a209a978f9154d514ddcc56aa944501e26dcb46981b5c64666445f55a5
- members, client, collector, grader, artifact, tokenizer, blind and targets are each {path,sha256}. Except for fixed stage members, separate ordinary collector and separate grader, the exact paths and hashes are already compiled in src/gate.rs and src/packet.rs. Require existing canonical regular files.
- gpu_uuid_hex = 7c813ad02151bb1d5efba3340b9a6a41
- out is a direct Wick ZFS child named codex-4415-frequency-train-run-... and must be fresh at first entry

FIT has exact keys schema uor-r4.4415-frequency-train-fit/1, identical scope, disposition PASS, reviewer, go = {path,sha256} of exact GO, and members = identical stage member object. Reviewer identity differs from author and issuer.

    runner=/mnt/plexpool/uor-r4-corpus/runs/private-4415-frequency-train-v2.NKEzFO6f/target/release/uor-p4-frequency-train
    "$runner" fit-after-release GO_JSON GO_SHA256 FIT_JSON FIT_SHA256
    "$runner" capture-after-fit GO_JSON GO_SHA256 FIT_JSON FIT_SHA256 FIT_MEMBERS_SHA256

The first command emits the exact fit-members.sha256 digest and the second emits the final requested run manifest digest. Each command owns /tmp/uor-r4-wick-gpu0.lock during its work, so do not acquire it externally in the caller. A fit failure leaves a partial unsealed path. A capture failure never seals the combined run. Preserve both while diagnosing. This release excludes any new/held inputs.
