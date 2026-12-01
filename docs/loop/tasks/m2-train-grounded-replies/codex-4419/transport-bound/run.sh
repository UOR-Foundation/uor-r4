#!/usr/bin/env bash
set -euo pipefail
umask 077

root=/mnt/plexpool/uor-r4-corpus/runs
fit="$root/codex-4418-writer-run-pod63229579-v6"
packet="$root/codex-4418-ordinary-packet.6jxiCAfj"
calibration="$root/codex-4418-writer-cold-gpu-pod63229579-v6"
device_bfs="$root/private-4418-source-writer-device-v6.b5dEyES9/objects/lexical-bfs.bin"
tokenizer="$root/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json"
capture=531bc8dcfaaaae0976b4c4dcda5e6187fbda4b5ffc9f39bcfc9d63a194f08e43
stage="$(cd "$(dirname "$0")" && pwd)"
cd "$stage"

printf '%s  %s\n' \
  'e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07' "$fit/members.sha256" \
  'c58905ca55b6ea79c0b8a65a408de7e345b47873cc869df4b74dba68236fde7c' "$packet/members.sha256" \
  '96ce2f22d63056ba7f37dcd9b26e0ddf1e96bfd869ff87ed5e71c60e66e92f76' "$calibration/members.sha256" \
  'a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51' "$device_bfs" \
  'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377' "$tokenizer" \
  'b2077f645a1004166cdebe95bade3dc8187623cb204d6efa4b400c8fb075f2a1' 'bfs.rs' \
  | sha256sum --check --strict > authentication.log
for directory in "$fit" "$packet" "$calibration"; do
  (cd "$directory" && sha256sum --check --strict members.sha256) >> authentication.log
done

# The four archives must be the one teacher tape rendered from the verified fit.
jq -e '.fit_steps == 670 and .fit_rows == 36 and .internal_blind_rows == 8
  and .fit_input_sha256 == "6e15614ff0039ce788d89858c7ec6c10f85c192c04606b46b136f6bdbcf060d8"
  and .fit_truth_sha256 == "696c59fbb0c3f0873b0b22861988e794b72bbf0d99b55e7f4007732a8dbfd9e1"
  and .artifact_sha256 == "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776"' \
  "$fit/fit.json" > fit-pin.log

# Use only the sixteen registered blind IDs, eight of which appear on the fit tape.
jq -es 'map(.id) | select(length == 16 and (unique | length) == 16)' "$packet/blind.jsonl" > registered.json
jq -er --slurpfile registered registered.json '
  select(.id as $id | $registered[0] | index($id))
  | [.id, .pair, .supported, .variant, (.target_ids|join(","))] | @tsv
' "$packet/fit.truth.jsonl" > truth.tsv

for arm in 441600-exposed 441600-masked 441601-exposed 441601-masked; do
  bundle="$fit/$arm.uorpw"
  actual=$(head -c 66128 "$bundle" | sha256sum | cut -d' ' -f1)
  trailer=$(tail -c 32 "$bundle" | od -An -v -tx1 | tr -d ' \n')
  test "$actual" = "$trailer"
  jq -er --slurpfile truth registered.json '
    select(.turn_id as $id | $truth[0] | index($id))
    | .evaluation as $ev
    | [
        .turn_id, .step, .prefix_len, $ev.applied_carry,
        .target, $ev.gold_prior_q48, $ev.gold_score_q48, ($ev.gold_addresses|join(",")),
        $ev.rival, $ev.rival_prior_q48, $ev.rival_score_q48, ($ev.rival_addresses|join(",")),
        $ev.token, $ev.prior_q48, $ev.score_q48, ($ev.winner_addresses|join(",")),
        $ev.gold_rank, $ev.gold_prior_rank, $ev.frozen_token
      ] | @tsv
  ' "$fit/$arm-teacher.jsonl" > "$arm.tsv"
done

jq -es --arg id "$capture" --slurpfile registered registered.json '
  any(.[]; .id == $id and .pair == 15 and .variant == "original" and
    (.supported | not) and .target_ids[0] == 287) and ($registered[0] | index($id) != null)
' "$packet/internal.truth.jsonl" > internal-pin.log
jq -er --arg id "$capture" '
  select(.id == $id and .steps[0].offset == 0)
  | .steps[0] as $step
  | [.seed, .arm, $step.prefix_sha256, $step.effective_carry,
      $step.writer.token, $step.writer.prior_q48, $step.writer.score_q48,
      ($step.writer.addresses|join(",")), $step.prior.token, $step.prior.mass_q48] | @tsv
' "$calibration/gpu-generations.jsonl" > internal-opening.tsv

jq -er '.model.vocab | to_entries | map(select(.value == 68 or .value == 1000
  or .value == 287 or .value == 799)) | sort_by(.value)[] | [.value, .key] | @tsv' \
  "$tokenizer" > token-pieces.tsv

/usr/bin/time -f '%e seconds, %M KiB peak RSS' -o build.time \
  rustc --edition 2021 -D warnings -C opt-level=3 -C overflow-checks=yes -o bound bound.rs
/usr/bin/time -f '%e seconds, %M KiB peak RSS' -o arithmetic.time \
  ./bound "$fit" "$stage" "$device_bfs" > bound.tsv
