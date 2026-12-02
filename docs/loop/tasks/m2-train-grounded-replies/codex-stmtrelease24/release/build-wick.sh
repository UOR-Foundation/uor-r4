#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?new release work root}")
factbind=$(realpath "${2:?sealed factbind writer}")
cd "$w"
echo '8f1fdf645af9761a3121ddd24a2e6db611d31413dbd2ab20a8a11892b7bac3ac' |
    diff - <(sha256sum "$factbind/CANDIDATE.sha256" | cut -d ' ' -f1)
(cd "$factbind" && sha256sum -c --quiet CANDIDATE.sha256 stock-inputs.sha256)
cp -a --reflink=auto "$factbind/source" "$w/source"
sha256sum -c --quiet "$factbind/source-tree.sha256"
awk '/^\+\+\+ b\// {print substr($2,3)}' recipe/writer.patch > changed-paths.txt
while IFS= read -r f; do
    chmod u+w "source/$(dirname "$f")" "source/$f"
done < changed-paths.txt
(cd source && patch --batch --forward --fuzz=0 -p1 -i "$w/recipe/writer.patch") > patch.log
cp recipe/statement_release.rs source/crates/uor-r4-discrete/src/
chmod u+w source/crates/uor-r4-integer/src/bin
mkdir source/crates/uor-r4-integer/src/bin/statement_release
cp recipe/batch.rs source/crates/uor-r4-integer/src/bin/statement_release/
cp recipe/donors.json donors.json
export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$w/target" CARGO_BUILD_JOBS=6
cargo build --release --offline --locked \
    --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml > build.log 2>&1
