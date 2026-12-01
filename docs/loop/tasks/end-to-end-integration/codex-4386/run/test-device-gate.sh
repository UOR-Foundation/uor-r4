#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
source "$here/device-gate.sh"
uuid=GPU-12345678-abcd-1234-abcd-123456789abc
fake_smi() {
    [[ $1 == -i && $2 == "$uuid" ]] || return 96
    case "$3" in
        --query-gpu=*)
            local observed=$uuid model="NVIDIA GeForce RTX 4090"
            [[ $mode != wrong ]] || observed=GPU-12345678-abcd-1234-abcd-123456789abd
            [[ $mode != laptop ]] || model+=" Laptop GPU"
            [[ $mode != 4090d ]] || model+="D"
            printf '%s, %s, 8.9, 8, 590.1\n' "$model" "$observed"
            ;;
        --query-compute-apps=*)
            case "$mode" in
                query-error) return 99 ;;
                occupied) printf '1234\n' ;;
                *) return 0 ;;
            esac
            ;;
        *) return 96 ;;
    esac
}
expect_status() {
    local expected=$1 candidate=$2 actual=0
    device_gate fake_smi "$candidate" >/dev/null || actual=$?
    [[ $actual == "$expected" ]] || { printf 'expected %s, got %s\n' "$expected" "$actual" >&2; exit 1; }
}
mode=clean; expect_status 0 "$uuid"; expect_status 64 bad-id
mode=wrong; expect_status 65 "$uuid"
mode=laptop; expect_status 65 "$uuid"
mode=4090d; expect_status 65 "$uuid"
mode=query-error; expect_status 89 "$uuid"
mode=occupied; expect_status 75 "$uuid"
printf '%s\n' 'Clean target accepted. Malformed UUID, mismatched observed UUID, process query failure and occupied GPU refused.'

# Exercise the complete launcher with a well-formed but unauthorized UUID.
# Portable realpath shim handles the metadata file on hosts without GNU realpath.
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
mkdir "$tmp/bin"
cat > "$tmp/bin/realpath" <<'SH'
#!/usr/bin/env bash
[[ $1 == -e && $2 == -- && $3 == "$GATE_TEST_DIR/go.json" ]] || {
    touch "$GATE_TEST_DIR/unexpected-resolution"
    exit 99
}
printf '%s\n' "$3"
SH
cat > "$tmp/bin/nvidia-smi" <<'SH'
#!/usr/bin/env bash
touch "$GATE_TEST_DIR/device-probed"
exit 99
SH
chmod +x "$tmp/bin/"*
hash() { sha256sum -- "$1" | cut -d' ' -f1; }
jq -n --arg uuid "$uuid" --arg runner "$(hash "$here/device.sh")" --arg gate "$(hash "$here/device-gate.sh")" \
    '{lab:"codex",unit:4386,decision:"v4-engineering-fixtures",gpu_uuid:$uuid,runner_sha256:$runner,gate_sha256:$gate}' > "$tmp/go.json"
if PATH="$tmp/bin:$PATH" GATE_TEST_DIR="$tmp" "$here/device.sh" "$tmp/missing-input" "$tmp/go.json" \
    "$(hash "$tmp/go.json")" GPU-12345678-abcd-1234-abcd-123456789abd "$tmp/missing-output"; then
    echo 'launcher accepted an unauthorized UUID' >&2
    exit 1
fi
[[ ! -e "$tmp/device-probed" && ! -e "$tmp/unexpected-resolution" && ! -e "$tmp/missing-output" ]]
echo 'Unauthorized valid UUID refused before device probe or input/output resolution.'
