#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
run=$(mktemp -d "$stage/host-only-fixtures.XXXXXXXX")
trap 'rm -rf -- "$run"' EXIT
host="$stage/target-host/release/kv-sequential-driver"
bin="$stage/target-device/release/kv-sequential-driver"
stock=/mnt/plexpool/uor-r4-corpus/runs/private-kv-omission-aot.VGc3lgec/stock.sm89.cubin
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
member=$(sha "$stage/upstream-driver-members.sha256")
go="$run/HOST-ONLY-PLANTED-GO"
fit="$run/HOST-ONLY-PLANTED-FIT"
out="/mnt/plexpool/uor-r4-corpus/runs/nonexistent-host-fixture-$(basename "$run")"
"$host" dry-run "$stage/fixture.json" | jq -e '.device_execution==false and .constructed_model==false and .stock_transitions==28 and .sequential_transitions==19'
jq -n --arg stock "$stock" --arg stock_sha "$(sha "$stock")" --arg member "$member" --arg out "$out" \
  --arg bin "$bin" --arg bi "$(sha "$bin")" --arg fixture "$stage/fixture.json" --arg fx "$(sha "$stage/fixture.json")" \
  --arg obs "$(sha "$stage/sequential.sm89.cubin")" '
  {schema:"uor-r4.kv-sequential-finite-go/1",issue:73,decision:"GO",scope:"synthetic-finite-wick-device",
   author:"PLANTED-HOST-AUTHOR",issuer:"PLANTED-HOST-ISSUER",out:$out,members_sha256:$member,
   gpu_uuid:"GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41",observer_sha256:$obs,
   stock:{path:$stock,sha256:$stock_sha},fixture:{path:$fixture,sha256:$fx},binary:{path:$bin,sha256:$bi}}' >"$go"
gsha=$(sha "$go")
write_fit(){
    jq -n --arg reviewer "$1" --arg go "$go" --arg gsha "$gsha" --arg member "$member" \
      --arg bin "$bin" --arg bi "$(sha "$bin")" '
      {schema:"uor-r4.kv-sequential-finite-fit/1",disposition:"PASS",scope:"synthetic-finite-wick-device",
       reviewer:$reviewer,members_sha256:$member,go:{path:$go,sha256:$gsha},binary:{path:$bin,sha256:$bi}}' >"$fit"
}
write_fit "PLANTED-HOST-REVIEWER"
"$host" preflight "$go" "$gsha" "$fit" "$(sha "$fit")" "$bin" "$member" | jq -e '.device_execution==false and .warmup==9'
write_fit "planted-host-author"
if "$host" preflight "$go" "$gsha" "$fit" "$(sha "$fit")" "$bin" "$member"; then exit 8; fi
write_fit "PLANTED-HOST-REVIEWER"
if "$host" preflight "$go" "$gsha" "$fit" "$(sha "$fit")" "$host" "$member"; then exit 9; fi
if "$host" device "$go" "$gsha" "$fit" "$(sha "$fit")" "$bin" "$member"; then exit 10; fi
[[ ! -e "$out" ]]
printf '%s\n' 'PASS host-only eligible receipt parsing; same author and wrong executable refused; host has no device arm'
