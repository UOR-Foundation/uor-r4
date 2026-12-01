# [codex] 4418 rented SM89 transfer and custody

The static inputs are ready on Wick ZFS. The model transport is 2,437,633,564 compressed bytes. Independently decoding the existing Zstandard file to a checksum stream recovered the pinned 3,987,940,843-byte P4 identity. The receiver stages the compressed and restored file, so their combined storage is 6,425,574,407 bytes plus the packet, executable closure, and results. [Transfer helper and exact pins](stream-inputs.sh)

The helper transfers the compressed P4, tokenizer, two aligned readers, fit input and fit truth, internal blind input, 16 blind cold conversations, and frozen masked bundle. It preserves their relative paths under the pod's real `/mnt/plexpool/uor-r4-corpus/runs` directory. It leaves all grading keys on Wick. Both 4418 phases must still use the device author's final pinned runner and release records. The previous device-stage manifest predates the writer integration.

## Controller and transport

The current wrapper's explicit `--gpu 4090 --count 1 --provider vast` selects one SM89 RTX 4090 offer. The unqualified GPU ladder starts with SM120. Vast placement filters verified, rentable datacenter offers for CUDA 12.8+, disk, reliability and download bandwidth. With `--wait`, the wrapper may try the Runpod backup after 30 minutes when the client is installed and no exact-driver filter is set. Live offer, rate and capacity checks belong to the top session at lease time. The existing main-checkout Rust provider adapter is executable on the Mac.

```bash
export UOR_POD_VAST_BIN="$HOME/uor-r4/local/pod-provider-target/debug/uor-r4-pod-provider"
podctl="$PWD/scripts/pod/uor-pod"
test -x "$UOR_POD_VAST_BIN"
```

The mock fixture at Wick `private-4418-transfer-control.LVyOxGou` passed 30 control bytes through `uor-pod ssh POD -- COMMAND`. Noninteractive SSH omits the TTY and preserves stdin. `uor-pod run` passed EOF to its launch SSH and explicitly detaches its child from stdin. The same mock confirmed the generated `CUDA_VISIBLE_DEVICES=0` and `/root/gpu0.lock`. Both provider lookup and SSH were fixtures. The wrapper uses the provider-resolved SSH address and disables OpenSSH host-key persistence for short-lived pods. The final GO binds and checks the GPU UUID through the native driver separately. Wrapper SHA-256 `ae99c794340291c123a0fe8fac5fe6a7ad1960c1928bed68f53538f63a64f364`.

After a leased pod exists and before staging bulk bytes, check the architecture, driver, installed tools and disk. The native Linux x86-64 runner needs `libcuda.so.1` and the host's glibc version demanded by its ELF. The staged inspection currently shows GLIBC_2.34 as the highest required symbol version. The three final device ELF objects and the saved BFS table must match the final release. A prebuilt runner requires no Rust toolchain or compiler at invocation. A no-bootstrap placement leaves the bootstrap-provided pod-side reaper absent, so it needs the detached external watcher armed by the controlling session.

```bash
"$podctl" ssh "$pod" -- '
    set -eu
    for tool in bash tar zstd sha256sum stat nvidia-smi flock; do command -v "$tool"; done
    uname -m
    getconf GNU_LIBC_VERSION
    ldconfig -p | grep -F libcuda.so.1
    mkdir -p /mnt/plexpool/uor-r4-corpus
    df -PB1 /mnt/plexpool/uor-r4-corpus
    nvidia-smi --query-gpu=index,name,uuid,compute_cap,driver_version,memory.total --format=csv,noheader,nounits
'
```

## Transfer from Wick

In this example `pod` is the exact leased provider ID, and `run_tag` is a simple, preselected lab-session slug. The Mac relays the pipe without storing its contents. Wick supplies the archive and the pod writes the inputs under its real absolute runs path. The runner authenticates canonical absolute paths for the model, executable and stage members, so a symbolic link to a different directory will be refused. An existing mount at the exact absolute path is usable after verifying its canonical path and available space. The example assumes a fresh pod with a nonexistent runs directory.

```bash
set -euo pipefail
[[ "$run_tag" =~ ^[a-z0-9-]+$ ]]
script="$PWD/docs/loop/tasks/m2-train-grounded-replies/codex-4418/device-transfer/stream-inputs.sh"
wick_runs=/mnt/plexpool/uor-r4-corpus/runs
wick_control=$(ssh wick 'mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4418-transfer-command.XXXXXXXX')
pod_stage="/workspace/uor-r4/4418-transfer-$run_tag"
pod_runs="$wick_runs"

ssh wick "umask 077; cat > '$wick_control/stream-inputs.sh'" < "$script"
"$podctl" ssh "$pod" -- "set -eu; umask 077; mkdir -p /mnt/plexpool/uor-r4-corpus; test \"\$(realpath -e /mnt/plexpool/uor-r4-corpus)\" = /mnt/plexpool/uor-r4-corpus; df -PB1 /mnt/plexpool/uor-r4-corpus; mkdir -m 700 -- '$pod_stage'; cat > '$pod_stage/stream-inputs.sh'" < "$script"

ssh wick "bash '$wick_control/stream-inputs.sh' export '$wick_runs'" |
    "$podctl" ssh "$pod" -- "bash '$pod_stage/stream-inputs.sh' accept '$pod_runs'"
```

The receiver temporarily names the restored P4 `p4.d11.partial`. It exposes `p4.d11` only after checking the raw byte length and hash. On a retry of this lease, preserve the incomplete runs tree under a unique sibling name before restoring the new tree at its same required absolute path. Check the restored artifact path before FIT and GO.

```bash
"$podctl" ssh "$pod" -- "
    set -eu
    test \"\$(realpath -e '$pod_runs')\" = '$pod_runs'
    p4='$pod_runs/20261126-antigravity-p4-qual-r2/artifacts/p4.d11'
    test \"\$(realpath -e \"\$p4\")\" = \"\$p4\"
"
```

Transfer the final runtime closure and FIT/GO records in a separate tar stream through the same SSH route. Preserve their exact released paths. The required object names under the final device stage are `objects/p4.sm_89.cubin`, `objects/source_entry.sm_89.cubin`, `objects/source-writer.sm_89.cubin` and `objects/lexical-bfs.bin`. Verify the final binary, object and source-manifest pins on the destination. Bind the actual SM89 UUID from the lease's GPU in the final GO, check it before launch, and invoke compute with `uor-pod run` under the same session and device index.

## Watch and return

Arm one detached watcher for the owned session before creating a lease. After placement it records the exact pod, lease session, physical index, UUID, and its own job or log. Renew through `uor-pod renew POD --lab codex --session SESSION` on confirmed staging or healthy compute progress. The harness lease watcher accepts the renewal command after `--`. It records lease renewal but leaves completion, custody and retirement to the job supervisor. Record terminal status from the detached job and preserve failed attempts. An SSH error leaves status unknown. The supervisor should repair the probe or return attempt while the lease remains owned. A healthy run continues across a lease-time review.

After the run exits, authenticate `members.sha256` before reading the result from the rented disk. Use the exact absolute run path from the GO record. The result stays on Wick during and after the stream.

```bash
result="$wick_runs/$result_basename"
[[ "$result_basename" =~ ^codex-4418-writer-run-[a-zA-Z0-9._-]+$ ]]
destination=$(ssh wick 'mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4418-return.XXXXXXXX')
manifest_sha=$("$podctl" ssh "$pod" -- "cd '$result' && sha256sum --check --quiet --strict members.sha256 && sha256sum members.sha256" | awk '{print $1}')
[[ "$manifest_sha" =~ ^[a-f0-9]{64}$ ]]

"$podctl" ssh "$pod" -- "tar -C '$result' --create --file=- ." |
    ssh wick "set -eu; cd '$destination'; tar --extract --file=- --no-same-owner; printf '%s  %s\n' '$manifest_sha' members.sha256 | sha256sum --check --strict; sha256sum --check --quiet --strict members.sha256"
```

Capture the exact wrapper job log and ledger receipt separately if they are outside the runner's result root. From Wick, create a sibling compressed archive, hash it, then independently extract the archive in a new private stage and recheck the model-run member manifest and its checksum.

```bash
ssh wick "set -eu
    umask 077
    custody=\$(mktemp -d '$wick_runs/codex-4418-custody.XXXXXXXX')
    mkdir -m 700 \"\$custody/readback\"
    tar -C '$destination' --zstd --create --file \"\$custody/result.tar.zst\" .
    cd \"\$custody\"
    sha256sum result.tar.zst > archive.sha256
    sha256sum --check --strict archive.sha256
    tar -C readback --zstd --extract --file result.tar.zst --no-same-owner
    cd readback
    printf '%s  %s\\n' '$manifest_sha' members.sha256 | sha256sum --check --strict
    sha256sum --check --quiet --strict members.sha256
    printf '%s\\n' \"\$custody\"
"
```

If the runner exits before writing its member manifest, save the wrapper job log, terminal exit code, and unique partial files under a separate failure receipt. Freeze that set after the job exits, hash the transferred files and read them back on Wick. Its receipt records the incomplete run.

Retire an owned, idle pod with the same `--lab` and `--session` and `down --confirm-archived` only after the Wick readback succeeds. The wrapper checks for active GPU locks and other leases, and the Vast destroy path waits until a successful provider listing omits the instance. Failed transfer or hash checks leave the owned pod and lease available for recovery. This audit created no pod and ran no model.
