#!/usr/bin/env bash
set -euo pipefail
device=${1:?AOT relation binary}
fit=${2:?relation fit directory}
group_path=${3:?frozen quartet identities}
"$device" finite
for arm in matched displaced; do
    /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$fit/$arm/device.time" \
        "$device" "$fit/projected/$arm.bin" "$group_path" "$fit/$arm"
done
