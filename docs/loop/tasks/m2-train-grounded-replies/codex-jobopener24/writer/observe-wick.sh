#!/usr/bin/env bash
set -euo pipefail

observer=$(realpath "${1:?empty observer directory}")
primary=$(realpath "${2:?sealed primary writer directory}")
recipe=$(realpath "$(dirname "$0")")
cd "$observer"
test "$(findmnt -n -o FSTYPE --target "$observer")" = zfs
test ! -e source
test ! -e target
printf '1b2f75166d8faf81bcccd92176b8d70a793b493edf12ebbb36ad3ad32ab64e89  %s\n' \
    "$primary/target/release/statement-release" | sha256sum -c --quiet
cp -a --reflink=auto "$primary/source" source
awk '/^\+\+\+ b\// {print substr($2,3)}' "$recipe/observer.patch" > changed-paths.txt
while IFS= read -r file; do
    chmod u+w "source/$(dirname "$file")" "source/$file"
done < changed-paths.txt
(cd source && patch --batch --forward --fuzz=0 -p1 -i "$recipe/observer.patch") > patch.log
mkdir -p cargo-home/git
cp -a --reflink=auto "$primary/cargo-home/registry" cargo-home/registry
cp -a --reflink=auto "$primary/cargo-home/git/db" cargo-home/git/db
export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME="$observer/cargo-home" CARGO_TARGET_DIR="$observer/target"
export CARGO_BUILD_JOBS=6
cargo build --release --offline --locked --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml \
    --bin statement-release > build.log 2>&1
sha256sum "$recipe/observer.patch" "$primary/target/release/statement-release" \
    changed-paths.txt patch.log build.log target/release/statement-release > OBSERVER.sha256
