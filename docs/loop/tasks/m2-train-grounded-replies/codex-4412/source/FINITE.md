# [codex] Prospective #73 finite sequential CUDA qualification

Private Wick ZFS staging for a future separate #73 run. No live authorization is supplied. No GPU or model has run. The host executable is built without CUDA. The exact dry-run command is

    target-host/release/kv-sequential-driver dry-run "$PWD/fixture.json"

It verifies the sole fixed fixture, confirms a 9-ID warmup and 10-ID continuation, and reports 28 stock plus 19 sequential input transitions. It creates no model and does not load CUDA. The eventual device binary creates only the deterministic synthetic 4096-slot, D1024, six-layer, four-branch, eight-head, 16-sub-key V4 model, with octave carry band, integer rescaled-square loss and the exact fixture seed 1,141,992,067. It has no model or corpus input argument.

Unchanged stock CUDA independently evaluates warmup and full warmup-plus-continuation. All intermediate winner IDs must match. Raw stock carry and shift at warmup must each be nonzero and agree with prepared Rust and the sequential observer. The actual stock-authenticated warmup state is reuploaded to CUDA for its continuation. The final raw banks must equal the unchanged stock full record. All sequential raw carry/shift, gates, selected PKM routes/read offsets, candidate scores/weights, reads and covered head/tail fields are compared online to prepared Rust. Four single-word corruptions at the warmup cut must be refused at their exact positions: device carry, Rust shift, device PKM route and Rust PKM read. These controls edit copies of actual captured words in the host verifier and never change the live state or kernels. Matched state is retained by digest plus counts only.

## Future reviewed dispatch

After #73 registration and separate independent FIT, call from this stage

    ./dispatch.sh REVIEWED_GO GO_SHA DETACHED_FIT FIT_SHA REVIEWED_MEMBERS_SHA

GO is schema uor-r4.kv-sequential-finite-go/1 with issue 73, scope synthetic-finite-wick-device, decision GO, issuer, author, gpu_uuid, members_sha256, observer_sha256, and canonical regular-file path/sha256 objects stock, fixture and binary. Specify out as a fresh direct child of /mnt/plexpool/uor-r4-corpus/runs. The target binary is target-device/release/kv-sequential-driver under this stage. FIT schema uor-r4.kv-sequential-finite-fit/1 includes the same scope and members_sha256, disposition PASS, reviewer distinct from issuer and author, exact GO path/sha256 and exact copied binary object. Supply actual trusted digest pins after review. The caller must have the shared Wick lease. The launcher verifies the external stage manifest and exact host bytes, the host performs preflight, and the CUDA executable authenticates its own running path and bytes. The CUDA path requires the inherited shared lock descriptor, exact local device identity and disabled JIT.

After successful host preflight, the launcher creates a fresh result directory before acquiring the lock or probing the GPU. It refuses existing destinations. Every subsequent failure gets sealed exit-code and artifact hashes in that directory. Retry only with a newly authorized output location. A refused authorization or failed directory creation does not get a run directory. The result records host preflight, pinned release copies, UUID/SM version, wall and peak host RSS via time, and pre/post device samples. These point samples cannot report energy or peak device memory. Runtime checks distinguish synthetic fixture coverage, unchanged stock raw endpoints, and prepared-vs-observer intermediate raw comparisons. This finite run does not establish five-arm ordinary generation, batch performance, a training-reference full field trace, or runtime acceleration.

## Host validation

Host and CUDA-feature builds are locked and offline. The synthetic host tests cover model-free dry-run, planted valid preflight, refusal of a same-author reviewer and alternate verifier binary, missing or wrong exact words, malformed warmup, missing shapes and inadmissible BOS. Host preflight fixtures are ephemeral and never dispatched. Actual finite qualification and the runtime corruption observations remain unrun. The predecessor manifests are retained verbatim and the dependency closure reverified.
