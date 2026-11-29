# Read the authenticated work list, then one diagnostic log per canonical shard.
function reject(reason) {
    print FILENAME ":" FNR ": " reason > "/dev/stderr"
    bad = 1
    exit 1
}
function require(keys,    fields, n, i) {
    n = split(keys, fields, " ")
    if (NF != n) reject("wrong metric count")
    for (i=1; i<=n; i++)
        if (!(fields[i] in metric)) reject("missing " fields[i])
}
BEGIN {
    split("0 1 2 4 8 16 24 32 64", orders, " ")
}
FILENAME == ARGV[1] {
    if (NF != 12 || $1 !~ /^s[1-3]-lane[0-9][0-9][0-9]-[0-9]+\.bin$/ || $1 in rows)
        reject("unexpected or duplicate work item")
    rows[$1] = $3 + 0
    for (i=1; i<=9; i++) expected[$1, i] = $(3+i) + 0
    work++
    next
}
FNR == 1 {
    if (shards && previous_fnr != 11) reject("incomplete previous shard log")
    n = split(FILENAME, path, "/")
    name = path[n-1] ".bin"
    if (!(name in rows) || seen[name]++) reject("unknown or duplicate shard log")
    shard_events = shard_cells = 0
    shards++
}
{
    previous_fnr = FNR
    delete metric
    for (i=1; i<=NF; i++) {
        if (split($i, field, "=") != 2 || field[2] !~ /^(0|[1-9][0-9]*)$/ || field[1] in metric)
            reject("invalid or duplicate metric")
        metric[field[1]] = field[2] + 0
    }
}
FNR == 1 {
    require("rows read_us setup_upload_depth_us explicit_peak_device_bytes per_sort_block_shared_bytes")
    if (metric["rows"] != rows[name]) reject("log row extent differs from work list")
    read_us += metric["read_us"]
    setup_us += metric["setup_upload_depth_us"]
    next
}
FNR <= 10 {
    require("order events cells sort_us count_us download_us serialize_us")
    depth = FNR - 1
    if (metric["order"] != orders[depth] || metric["events"] != expected[name, depth] ||
        metric["cells"] > metric["events"]) reject("unexpected depth, votes or cells")
    shard_events += metric["events"]
    shard_cells += metric["cells"]
    sort_us += metric["sort_us"]
    count_us += metric["count_us"]
    download_us += metric["download_us"]
    serialize_us += metric["serialize_us"]
    depths++
    next
}
FNR == 11 {
    require("events cells publish_us total_us")
    if (metric["events"] != shard_events || metric["cells"] != shard_cells)
        reject("log summary disagrees with depth totals")
    publish_us += metric["publish_us"]
    total_us += metric["total_us"]
    events += metric["events"]
    next
}
{ reject("unexpected line after shard summary") }
END {
    if (bad || work != 1920 || shards != work || depths != 9*work || previous_fnr != 11)
        exit 1
    subtotal = read_us + setup_us + sort_us + count_us + download_us + serialize_us + publish_us
    if (subtotal > total_us) exit 1
    printf "shards\t%d\ndepth_rows\t%d\nevents\t%.0f\n", shards, depths, events
    printf "read_us\t%.0f\nsetup_upload_depth_us\t%.0f\nsort_us\t%.0f\ncount_us\t%.0f\n", read_us, setup_us, sort_us, count_us
    printf "download_us\t%.0f\nserialize_us\t%.0f\npublish_us\t%.0f\ntotal_us\t%.0f\nother_us\t%.0f\n", download_us, serialize_us, publish_us, total_us, total_us - subtotal
}
