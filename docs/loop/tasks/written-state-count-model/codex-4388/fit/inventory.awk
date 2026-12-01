# Input is already SHA-256 pinned. Reconcile its schedule and produce a per-shard work list.
BEGIN { FS = OFS = "\t"; split("0 1 2 4 8 16 24 32 64", orders, " ") }
NR == 1 {
    if ($0 != "file\tstage\tlane\thalo_start\towned_start\towned_end\tsha256\torder0\torder1\torder2\torder4\torder8\torder16\torder24\torder32\torder64")
        bad = 1
    stage = 1; lane = 0; first = 0
    next
}
{
    if (NF != 16 || bad) { bad = 1; next }
    length_lane = stage == 3 ? 258561 : 518657
    halo = first > 64 ? first - 64 : 0
    end = halo + 131072
    if (end > length_lane) end = length_lane
    name = sprintf("s%d-lane%03d-%07d.bin", stage, lane, first)
    if (stage > 3 || $1 != name || $2 != stage || $3 != lane || $4 != halo || $5 != first || $6 != end ||
        length($7) != 64 || $7 !~ /^[0-9a-f]+$/) bad = 1
    row = $1 OFS $7 OFS (end - halo)
    for (i=1; i<=9; i++) {
        n = $(7+i)
        if (n !~ /^(0|[1-9][0-9]*)$/ || n > end-first || (i>1 && n > $(6+i))) bad = 1
        row = row OFS n
        sum[i] += n
    }
    if (!bad) print row
    physical += end - halo
    first = end
    if (end == length_lane) {
        first = 0
        if (++lane == 192) { lane = 0; stage++ }
    }
}
END {
    if (bad || stage != 4 || NR != 1921 || physical != 248894016) exit 1
    for (i=1; i<=9; i++) printf "%d\t%.0f\n", orders[i], sum[i] > mass_file
}
