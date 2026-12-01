#!/bin/sh
set -eu
dest=${1:?pass an existing destination directory}
unit=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
pin=0e74766ca27b7495cc4199dfa91c26925abeb60d
trainer=docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/main.rs
rotor=crates/uor-r4-native-vector/src/butterfly_rotor.rs
mkdir -p "$dest/src"
cp "$unit/Cargo.toml" "$unit/Cargo.lock" "$dest/"
git -C "$unit" show "$pin:$trainer" > "$dest/trainer.rs.pinned"
git -C "$unit" show "$pin:$rotor" > "$dest/rotor.rs.pinned"
src="$dest/trainer.rs.pinned"
{
    cat <<'RUST'
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;
RUST
    sed -n '46,47p;68,69p;71,72p;89p;111,208p;275,375p' "$src"
    sed -n '98,106p' "$dest/rotor.rs.pinned"
    sed -n '1877,1884p' "$src" > "$dest/pack-loop.rs.pinned"
    cat "$unit/observe.rs"
    sed -n '1717,1737p;1740,1786p' "$src"
    cat "$unit/observe-tail.rs"
    cat "$dest/pack-loop.rs.pinned" "$unit/observe-pack-tail.rs"
} > "$dest/src/main.rs"
