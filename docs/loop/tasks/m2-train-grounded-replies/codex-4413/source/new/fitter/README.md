# Prospective real K/V fitter, v2.1

This stage is an offline build and verification package. It leaves v1 and v2 untouched. The finite physical qualification, live GO and detached independent FIT do not exist in this stage. No CUDA context, model forward, training, ordinary evaluation or held data was used.

## Host verification

    ./build-offline.sh
    sha256sum --strict -c source-closure.sha256
    sha256sum --strict -c members.sha256
    base=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj
    tok=/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
    target/host/release/v4-real-kv-fitter host-controls "$base/packet-stage-v1/packet" "$base/run-v4/census/private-candidates.jsonl" "$tok"

The host executable has no CUDA feature and no fit entry. Its packet transcript repeats v1 byte for byte. The archived syscall traces show the host preflight and a rejected empty-evidence dispatch used no CUDA device path or library, and the rejected dispatch never opened the Wick GPU lock. Planted tests exercised successful **synthetic host-only** parsing, synthetic scope rejected in real mode, same bytes at another GO or binary identity, missing non-author review, empty FIT, empty finite capture and stdout, wrong stock cubin, a failed signed check, and inert finite credit. Tests create only temporary, explicitly synthetic receipt contents. The source manifest enumerates the complete input tree including local crate copies and the Cargo-vendored registry dependency tree. Both builds use the same sealed lockfile in offline mode; the device executable is stable across later GO documents.

## Future launch binding

All pins are JSON objects with canonical absolute regular-file path and lowercase SHA-256. The separately supplied GO and FIT paths and SHA-256 pins must come from the project's reviewed release custody. A byte digest authenticates the supplied review document against that external pin. Authorized project custody supplies the reviewer and issuer identities.

- The future physical qualifier still runs separately. Its future capture wrapper schema `uor-r4.kv-finite-physical-capture/1` has `scope=real-wick-device`, `command=synthetic-device`, `exit_code=0`, the Wick GPU UUID in `device`, `sm=[8,9]`, and `driver` and `stdout` pins. The driver is allowlisted by immutable path and binary SHA. The wrapper and `synthetic-device.stdout.json` reside together under Wick runs. The parser reads the actual driver's stdout schema `uor-r4.synthetic-kv-omission-device/1`, validating exact fixture geometry, all three cubins, binary SHA, 24 supervised IDs, physical UUID, all four ordered arms, prescribed sink nonzeros, and the signed full-flat, loss/carry/shift, and optimizer checks. Distinct treatment/decoy sinks, isolated observer checks and hardware identity are enforced by the pinned driver's successful exit before it emits this stdout.
- The future GO schema `uor-r4.real-kv-go/2` has `scope=real-wick-device`, `decision=GO`, `issued_by`, `fitter_author`, exact `binary`, `host_verifier`, `launcher`, `sources` (the source-closure manifest), `finite` (physical wrapper), `parent`, `packet_members`, `candidates` and `tokenizer` file pins, `stock_cubin`, `omission_cubin`, the Wick GPU UUID in `device`, `optimizer=write`, `sweeps=32`, and ordered `plans=["stock-unmasked","zero-redirection","omit-asked","omit-rival"]`. The absolute `out` must name a fresh child of the Wick runs directory.
- The detached reviewer uses schema `uor-r4.real-kv-fit/2`, same scope, `disposition=PASS`, `reviewer` distinct from author and issuer, and exact copied `go`, `binary`, `host_verifier`, `sources` and `finite` pins. The GO is written and hashed first. The detached FIT binds that hash afterward. The exact executable already exists when both receipts are written. Neither hashes the other cyclically. The release parser rejects unknown JSON fields.

The future launcher invocation is `./dispatch.sh REVIEWED_GO GO_SHA INDEPENDENT_FIT FIT_SHA REVIEWED_MEMBERS_SHA`. Before executing the host verifier, the launcher checks its exact bytes and path against the externally pinned members manifest, GO and detached FIT. Host preflight verifies every pin and dependency file before taking the Wick lock. The launcher checks the physical UUID and compute capability and requires an idle device. Each fitter invocation independently authenticates its executable through `/proc/self/exe` and repeats the release checks before opening the packet or CUDA. A sealed registration and non-author review must precede any real dispatch.

## Step and arm outcomes

All fitted arms use the same native ordinary targets, 4 directional blocks, 32 sweeps, 128 grouped steps, 3,072 supervised IDs including EOS, the same initial crossed checkpoint, and the same AdamW schedule. The frozen reference is the original crossed checkpoint. Stock uses one four-lane backward pass per update (128 per fit). Every other arm uses one stock shadow and one redirected pass per update (256 per fit). These extra passes reprocess the same rows and do not add an optimizer update or supervised example. They, full-flat readback, and per-step K/V weight and M/V readback add physical work. Timings and relative speed remain unmeasured.

Each arm produces `summary.json` (schema `uor-r4.real-kv-fitter/2`), `checkpoint.bin`, and `steps.jsonl`. Steps bind exact source masks, stock/applied gradient SHA, disjoint lane/bank sink counts and hashes, number of effective K/V gradient changes, and post-update weight, M and V hashes separately for both allowed banks. Complete protected weight and M/V hashes verify against the start and include Q. Native checkpoint bytes reopen exactly.

The launcher runs `compare` with four externally pinned summaries. It joins every ledger row against the packet schedule and source-mask hash, joins checkpoints and ledgers to summaries, and requires stock and zero-redirection to match exact gradients, loss, per-step K/V weights and moments, and final checkpoint bytes. It reports per-bank/lane nonzeros, effective gradient deltas and state changes. A zero sink, grouped cancellation, a gradient delta without final weight divergence, and effective saved weight divergence are distinct outcomes. An attributable two-arm weight contrast needs both omission arms to reach effective checkpoint treatment and to produce differing final checkpoints. An inert or aliased treatment is retained as data and does not qualify that contrast. Ordinary generation and any scientific performance claim remain a separate readout.

## v2.1 launcher controls

`./launcher-host-tests.sh` uses a stub for both the GPU query and the candidate host executable. A successful empty PID query passes. An active PID or query exit 42 with empty stdout refuses. A host fixture with all three matching identity pins runs exactly once. An incorrect external manifest pin, same host bytes at a different FIT path, and changed host bytes each leave its run sentinel absent. The planted JSON is incomplete and explicitly labeled as incapable of authorizing a run.
