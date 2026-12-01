#!/usr/bin/env bash
# CPU-only controls for the two readers of the external native TRAIN seal.
set -euo pipefail
umask 077
unit=$(realpath "$(dirname "$0")/..")
scratch=$(mktemp -d "${TMPDIR:-/tmp}/uor-4411-native-seal-test.XXXXXXXX")
trap 'rm -r -- "$scratch"' EXIT

for reader in "$unit/count-comparison/verify-native.sh" "$unit/transfer/release-lib.sh"; do
    (
        # shellcheck disable=SC1090
        source "$reader"
        fixture="$scratch/$(basename "$reader")"
        run="$fixture/train-run-v1"
        mkdir -p "$run"
        manifest="$fixture/train-run-v1-members.sha256"
        printf 'synthetic\n' > "$run/grade.json"
        (cd "$run"; sha256sum ./grade.json) > "$manifest"

        # Use the exact native run-train.sh emitter, including /../ in the path.
        sha256sum "$run/../train-run-v1-members.sha256" > "$run/SEALED"
        verify_native_run_seal "$run" "$manifest" "$(sha "$run/SEALED")"
        (cd "$run"; sha256sum --strict --quiet -c "$manifest")

        # Same manifest bytes, wrong destination.
        cp "$manifest" "$fixture/unrelated.sha256"
        sha256sum "$fixture/unrelated.sha256" > "$run/SEALED"
        if (verify_native_run_seal "$run" "$manifest" "$(sha "$run/SEALED")") 2> "$fixture/rejected"; then exit 1; fi
        grep -Fx 'native run seal points to the wrong member manifest' "$fixture/rejected"

        # Duplicate seal records with alias paths and the same valid digest.
        sha256sum "$manifest" "$run/../train-run-v1-members.sha256" > "$run/SEALED"
        if (verify_native_run_seal "$run" "$manifest" "$(sha "$run/SEALED")") 2> "$fixture/rejected"; then exit 1; fi
        grep -Fx 'expected one native run seal record' "$fixture/rejected"

        # A single valid seal can still wrap a malformed or duplicate member list.
        (cd "$run"; sha256sum ./grade.json ././grade.json) > "$manifest"
        sha256sum "$manifest" > "$run/SEALED"
        if (verify_native_run_seal "$run" "$manifest" "$(sha "$run/SEALED")") 2> "$fixture/rejected"; then exit 1; fi
        grep -Fx 'invalid or duplicate native run member destination' "$fixture/rejected"
        (cd "$run"; sha256sum ./grade.json ./grade.json) > "$manifest"
        sha256sum "$manifest" > "$run/SEALED"
        if (verify_native_run_seal "$run" "$manifest" "$(sha "$run/SEALED")") 2> "$fixture/rejected"; then exit 1; fi
        grep -Fx 'invalid or duplicate native run member destination' "$fixture/rejected"
        printf 'PASS %s\n' "$reader"
    )
done
