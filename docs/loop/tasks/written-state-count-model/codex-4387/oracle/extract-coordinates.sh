#!/bin/sh
set -eu
dest=${1:?pass a build directory}
unit=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
sh "$unit/extract.sh" "$dest"
src="$dest/src/main.rs"
sed '
/^    lanes_mask: Vec<Vec<u8>>,$/a\
    source_ranges: Vec<Vec<(usize, usize)>>,
/^    let mut lane_lens = vec!\[0usize; batch_size\];$/a\
    let mut source_ranges = vec![Vec::new(); batch_size];
/^        lanes_tok\[min_lane\].extend_from_slice(\&tokens\[ds\.\.de\]);$/a\
        source_ranges[min_lane].push((ds, de));
/^        lanes_mask,$/a\
        source_ranges,
/^        observed\["eos_emphasis_shift"\]/a\
        observed["coordinates"] = coordinates(plan, seq_len);
' "$src" > "$dest/instrumented.rs"
test "$(rg -c 'source_ranges\[min_lane\].push' "$dest/instrumented.rs")" = 1
test "$(rg -c 'observed\["coordinates"\]' "$dest/instrumented.rs")" = 1
cat "$unit/coordinates.rs" >> "$dest/instrumented.rs"
mv "$dest/instrumented.rs" "$src"
