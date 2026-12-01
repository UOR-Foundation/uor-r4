BEGIN {
    FS = OFS = "\t"
    split("0 1 2 4 8 16 24 32 64", orders, " ")
}
function refuse() { bad = 1; exit 1 }
/^$/ { refuse() }
FILENAME == ARGV[1] {
    if (FNR == 1) {
        if ($0 != "name\tstratum\thistory_start\thistory_end\toriginal_rows\ttarget_rows") refuse()
        next
    }
    if (NF != 6 || ($2 != "parent" && $2 != "adapt")) refuse()
    if ($2 == "parent" && num["adapt"] > 0) refuse()
    if ($1 != sprintf("%s-%06d.bin", $2, num[$2]++)) refuse()
    for (i = 3; i <= 6; i++) if ($i !~ /^(0|[1-9][0-9]*)$/) refuse()
    if ($3 != edge[$2] + 0 || $4 <= $3 || $5 > 32768 || $6 < 1 || $6 > $5 - ($4 - $3)) refuse()
    edge[$2] = $4
    shard[++shards] = $1
    stratum[$1] = $2
    targets[$1] = $6
    next
}
FILENAME == ARGV[2] {
    if (FNR == 1) {
        if ($0 != "name\torder\teligible_updates") refuse()
        next
    }
    tier = (FNR - 2) % 9 + 1
    index_in_manifest = int((FNR - 2) / 9) + 1
    if (NF != 3 || $1 != shard[index_in_manifest] || $2 != orders[tier] ||
        $3 !~ /^(0|[1-9][0-9]*)$/ || $3 > targets[$1]) refuse()
    if (tier <= 2 && $3 != targets[$1]) refuse()
    mass[stratum[$1], tier] += $3
    seen++
    next
}
FILENAME == ARGV[3] {
    if (FNR == 1) {
        if ($0 != "order\tparent_events\tadaptation_events\ttotal_events") refuse()
        next
    }
    tier = FNR - 1
    if (NF != 4 || tier > 9 || $1 != orders[tier] ||
        $2 != mass["parent", tier] || $3 != mass["adapt", tier] || $4 != $2 + $3) refuse()
    checked++
}
END {
    if (bad || edge["parent"] != parents || edge["adapt"] != adaptations ||
        shards != expected_shards || seen != 9 * shards || (full && checked != 9)) exit 1
    for (i = 1; i <= 9; i++) print orders[i], mass["parent", i] + mass["adapt", i]
}
