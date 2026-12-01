#!/usr/bin/env bash
# Emit the Wick input locations. prepare-release.sh authenticates their bytes.
set -euo pipefail
umask 077
script=$(dirname "$(realpath "$0")")
source "$script/release-lib.sh"
short_host
[[ $# == 3 && $1 == finite || $# == 4 && $1 == train ]] ||
    fail 'usage: make-spec.sh finite AOT_BUILD TOOL | train AOT_BUILD TOOL FINITE_OUTPUT'
phase=$1; build=$(realpath "$2"); tool=$(realpath "$3")
stock="$runs/20261128-codex-4380.f8bJahlc/integer-build"
native="$runs/codex-4411-recurrent.zh5StPOb"
packet="$native/train-v1"
prior="$runs/codex-4408-crossed-facts.s1RaxY3d/train-v1"
old="$runs/codex-4388-count-fit.k6ljUxeu/rental-readback.AFQOEHKS/fit-output/fit"
finite=${4:-}
jq -n --arg build "$build" --arg tool "$tool" --arg stock "$stock" --arg phase "$phase" \
  --arg dispatch_members "$(dirname "$script")/source-members.sha256" \
  --arg native "$native" --arg packet "$packet" --arg prior "$prior" --arg old "$old" \
  --arg finite "$finite" --arg root "$runs" '
  {shard:($build+"/bin/shard"),merge:($build+"/bin/merge"),tool:$tool,dispatch_members:$dispatch_members,
   replay:($stock+"/replay"),numeric:($stock+"/table"),
   host_build:($build+"/HOST-BUILD-SEALED"),host_members:($build+"/built-members.sha256"),
   elf_seal:($build+"/EXACT-ELF-SEALED"),elf_members:($build+"/EXACT-ELF-MEMBERS"),
   shard_sass:($build+"/audit/shard.sass"),merge_sass:($build+"/audit/merge.sass"),
   replay_sass:($stock+"/replay.sass-audit"),
   fixture:($build+"/host-finite/short/fixture.rows"),expected:($build+"/host-finite/short/expected.cells"),
   host_exact_table:($build+"/host-finite/exact/table.bin"),host_exact_global:($build+"/host-finite/exact/global.cells")
  } + (if $phase=="finite" then {} else
  {base:($old+"/global.cells"),
   tokenizer:($root+"/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json"),
   client:($root+"/codex-4388-historical.NDzvBA1L/score-tools/count-client"),
   adapter:($native+"/count-client-target/release/v4-recurrent-count-client"),
   adapter_controls:($native+"/count-client-controls-v1/controls.json"),
   packet_members:($packet+"/members.sha256"),packet_seal:($packet+"/SEALED"),
   projection:($packet+"/projection.json"),truth:($packet+"/truth.json"),
   aligned:($packet+"/aligned.jsonl"),exchanged:($packet+"/exchanged.jsonl"),
   crossed_blind:($prior+"/blind.jsonl"),crossed_labels:($prior+"/crossed.jsonl"),
   crossed_joins:($prior+"/joins.jsonl"),crossed_order:($prior+"/order.json"),
   previous_finite_receipt:($finite+"/qualification.json"),
   previous_finite_members:($finite+"/members.sha256"),previous_finite_seal:($finite+"/SEALED")}
   end)'
