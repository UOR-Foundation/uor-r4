#!/usr/bin/env bash
# Read sealed pilot metrics only. Render byte counts and wall times for each measured operation.
set -euo pipefail
cd "${1:?sealed pilot root}"
test -f COMPLETE
sha256sum --strict --status -c members.sha256
printf 'stage\tname\tevents\tcells\tcell_bytes\texplicit_device_bytes\telapsed_seconds\tpeak_host_KiB\n'
for f in pilot/{parent,adapt}-*.mass; do
    stem=${f%.mass}
    events=$(awk '{n+=$2}END{print n+0}' "$f")
    cells=$(awk '{n+=$3}END{print n+0}' "$f")
    device=$(sed -n 's/.*explicit_peak_device_bytes=\([0-9]*\).*/\1/p' "$stem.log")
    read -r sec rss < "$stem.time"
    printf 'shard\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "${stem##*/}" "$events" "$cells" "$(stat -c%s "$stem.cells")" "$device" "$sec" "$rss"
done
for arm in pilot/budget-*; do
    log="$arm/merge.log"
    cells=$(sed -n 's/.* global_cells=\([0-9]*\).*/\1/p' "$log")
    device=$(sed -n 's/.* gpu_allocated_bytes=\([0-9]*\).*/\1/p' "$log")
    read -r sec rss < "$arm/merge.time"
    printf 'merge\t%s\t-\t%s\t-\t%s\t%s\t%s\n' "${arm##*/}" "$cells" "$device" "$sec" "$rss"
done
