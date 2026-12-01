#!/usr/bin/env bash
set -euo pipefail
umask 077
stage="$(dirname "$(realpath "$0")")"
source "$stage/launch-checks.sh"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp"/{bin,target/host/release}
cat > "$tmp/bin/nvidia-smi" <<'STUB'
#!/usr/bin/env bash
printf '%s' "${PLANTED_PIDS:-}"
exit "${PLANTED_QUERY_STATUS:-0}"
STUB
chmod 700 "$tmp/bin/nvidia-smi"
PATH="$tmp/bin:$PATH"
export PLANTED_QUERY_STATUS=0 PLANTED_PIDS=
idle_compute_pids FAKE-UUID
PLANTED_PIDS=4382
if idle_compute_pids FAKE-UUID; then exit 1; fi
PLANTED_PIDS= PLANTED_QUERY_STATUS=42
if idle_compute_pids FAKE-UUID; then exit 1; fi
printf '%s\n' 'PASS idle query success; refused active PID and exit 42 with empty stdout'

host="$tmp/target/host/release/v4-real-kv-fitter"
cat > "$host" <<'STUB'
#!/usr/bin/env bash
printf yes > "$SENTINEL"
STUB
chmod 700 "$host"
export SENTINEL="$tmp/ran"
go="$tmp/planted-go.json"
fit="$tmp/planted-fit.json"
h=$(artifact_sha "$host")
printf '%s  target/host/release/v4-real-kv-fitter\n' "$h" > "$tmp/members.sha256"
members=$(artifact_sha "$tmp/members.sha256")
jq -n --arg path "$host" --arg hash "$h"     '{schema:"uor-r4.real-kv-go/2", scope:"real-wick-device", decision:"HOST-TEST-FIXTURE-NEVER-AUTHORIZED",host_verifier:{path:$path,sha256:$hash}}' > "$go"
gs=$(artifact_sha "$go")
write_fit(){
    jq -n --arg path "$1" --arg hash "$2" --arg go "$go" --arg gs "$gs"         '{schema:"uor-r4.real-kv-fit/2", scope:"real-wick-device", disposition:"HOST-TEST-FIXTURE-NEVER-AUTHORIZED",
          go:{path:$go,sha256:$gs},host_verifier:{path:$path,sha256:$hash}}' > "$fit"
}
run_only_after_check(){
    verify_host "$tmp" "$1" "$go" "$gs" "$fit" "$2" "$host" || return
    "$host"
}
write_fit "$host" "$h"
fs=$(artifact_sha "$fit")
run_only_after_check "$members" "$fs"
test -f "$SENTINEL"
rm -- "$SENTINEL"
if run_only_after_check "$h" "$fs"; then exit 1; fi
test ! -e "$SENTINEL"
cp -- "$host" "$tmp/same-content-wrong-path"
write_fit "$tmp/same-content-wrong-path" "$h"
if run_only_after_check "$members" "$(artifact_sha "$fit")"; then exit 1; fi
test ! -e "$SENTINEL"
write_fit "$host" "$h"
fs=$(artifact_sha "$fit")
printf '# tampered\n' >> "$host"
if run_only_after_check "$members" "$fs"; then exit 1; fi
test ! -e "$SENTINEL"
printf '%s\n' 'PASS verified host executes; bad external manifest, same bytes at another FIT identity, and tampered host never execute'
