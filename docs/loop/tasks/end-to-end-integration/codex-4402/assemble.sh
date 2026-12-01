#!/usr/bin/env bash
# Assemble the authenticated domain panels without giving grading truth to the ordinary client.
set -euo pipefail
umask 077
squad=$1
donor=$2
out=$3
mkdir "$out"
for dir in "$squad" "$donor"; do
  truth_projection=$(jq -er .projection_sha256 "$dir/truth.json")
  printf '%s  %s\n' "$truth_projection" "$dir/projection.json" | sha256sum -c - >/dev/null
done
jq -cs '.[0] as $s | .[1] as $d | if $s.schema!=$d.schema or $s.tokenizer_sha256!=$d.tokenizer_sha256 then error("projection schemas") else $s | .rows=(($s.rows+$d.rows)|sort_by(.id)) end' "$squad/projection.json" "$donor/projection.json" >"$out/projection.json"
pin=$(sha256sum "$out/projection.json" | cut -d' ' -f1)
jq -cs --arg p "$pin" '.[0] as $s | .[1] as $d | $s | .projection_sha256=$p | .rows=(($s.rows+$d.rows)|sort_by(.id))' "$squad/truth.json" "$donor/truth.json" >"$out/truth.json"
jq -cs '.[0] as $s | .[1] as $d | $s | .pairs=(($s.pairs+$d.pairs)|sort_by(.pair))' "$squad/roster.json" "$donor/roster.json" >"$out/roster.json"
jq -en --slurpfile p "$out/projection.json" --slurpfile t "$out/truth.json" --slurpfile f "$out/roster.json" '
 $p[0].rows as $p | $t[0].rows as $t | $f[0].pairs as $f |
 ($p|map(.id))==[range(128)] and ($t|map(.id))==[range(128)] and ($f|map(.pair))==[range(32)] and
 ([$f[]|.a,.b]|map(.id)|sort)==[range(64)] and
 all($f[]|.a,.b;. as $r| $p[$r.id].prefix==$r.prefix and $t[$r.id].original==$r.expected and $t[$r.id].cohort=="fit") and
 all($t[];. as $r | $t[$r.partner_id] as $s | $s.partner_id==$r.id and $s.original==$r.exchanged and $r.pair==$s.pair and $s.domain==$r.domain and $s.cohort==$r.cohort and $r.original!=$s.original and (.original|last)==1) and
 ($t|group_by([.domain,.cohort])|map(length))==[32,32,32,32] and
 ($p|all(.[]; (.prefix|length)<=1078 and (keys|sort)==["id","messages","prefix"]))
 ' > "$out/crosscheck.json"
(cd "$out" && sha256sum projection.json truth.json roster.json crosscheck.json > members.sha256)
