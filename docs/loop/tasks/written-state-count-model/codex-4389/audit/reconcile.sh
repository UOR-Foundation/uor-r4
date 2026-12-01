#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ $# != 4 ]]; then
    echo "usage: bash reconcile.sh RESTORED_PACKET PRIMARY_PAIRS TRAIN_TAPE EXACT_TABLE" >&2
    exit 2
fi
packet=$(realpath "$1")
primary=$(realpath "$2")
tape=$(realpath "$3")
table=$(realpath "$4")
sealed="$packet/independent"
work=$(mktemp -d)
cd "$work"
export LC_ALL=C
(cd "$packet" && sha256sum --strict --status -c members.sha256)
# The packet seals source and reference outputs. Rebuild in scratch, keeping the
# historical executable digest in its original ledger for provenance only.
rustc --edition 2021 -O "$sealed/scan.rs" -o scan
printf '%s  %s\n' 04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072 "$tape" \
  fbe3670529636748146dde95f1bd5323ba73ed71dd496038b505bb924b88c06f "$table" | sha256sum --strict --status -c -
jq -r '[.pair, .side, .id, (.prefix | join(","))] | @tsv' "$tape" | ./scan "$table" > replay.tsv 2> replay.txt
cmp "$sealed/pairs.tsv" replay.tsv
cmp "$sealed/summary.txt" replay.txt
jq -r '[.pair, .side, (.prefix | join(","))] | @tsv' "$tape" |
  perl -MDigest::SHA=sha256_hex -lane 'print join("\t", @F[0,1], sha256_hex(pack("v*", split(/,/, $F[2]))))' > fingerprints.tsv
awk -F '\t' 'BEGIN { OFS="\t"; split("0 1 2 4 8 16 24 32 64", depths, " ") }
  function deepest(mask, i) {
    for (i=1; mask>=2; i++) mask=int(mask/2)
    return depths[i]
  }
  NR==FNR { hash[$1,$2]=$3; next }
  FNR>1 {
    if (!(($1,"A") in hash) || !(($1,"B") in hash)) exit 1
    print hash[$1,"A"], hash[$1,"B"], $2, deepest($3), deepest($4), $11, $12
  }' fingerprints.tsv replay.tsv | sort > normalized-independent.tsv
jq -er '.rows[] | [.prefix_sha256[], .shared_suffix_ids, .entry_depths[], (if .same_entry_key then 1 else 0 end), (if .all_continuations_certified then 1 else 0 end)] | @tsv' "$primary" |
  sort > normalized-primary.tsv
test "$(wc -l < normalized-independent.tsv)" -eq 89
test "$(wc -l < normalized-primary.tsv)" -eq 89
test "$(cut -f1,2 normalized-independent.tsv | uniq | wc -l)" -eq 89
cmp normalized-independent.tsv normalized-primary.tsv
jq -e '.summary | .pairs == 89 and .same_entry_key == 89 and .all_continuations_certified == 89 and .continuation_inconclusive == 0 and .entry_depth_per_side == {"4":172,"8":6}' "$primary" >/dev/null
printf 'pair_prefix_digest_entry_depth_shared_tail_certificate_agreement=89/89\n'
sha256sum "$primary" normalized-independent.tsv normalized-primary.tsv
