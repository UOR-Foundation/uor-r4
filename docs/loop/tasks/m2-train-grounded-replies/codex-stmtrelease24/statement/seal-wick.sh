#!/usr/bin/env bash
set -euo pipefail
statement=$(realpath "${1:?statement root}")
finite=${2:?relative final finite root}
cd "$statement"
test ! -e CANDIDATE.sha256
test "$(cat "$finite/reader.check")" = true
test "$(cat "$finite/writer.check")" = true
(cd "$finite" && sha256sum --check --quiet FINITE.sha256)
prior=../../20261124-codex-factbind
(cd "$prior/reader" && sha256sum --check --quiet BINDING.sha256)
(cd "$prior/writer" && sha256sum --check --quiet executables.sha256)
date -u +'%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
"$HOME/.cargo/bin/rustup" run 1.97.1 rustc -Vv > toolchain.txt
{
  sha256sum Cargo.toml Cargo.lock reader.rs support.json finite-wick.sh seal-wick.sh \
    CANDIDATE.utc toolchain.txt bin/native-statement-reader "$finite/FINITE.sha256" \
    "$prior/reader/BINDING.sha256" "$prior/writer/executables.sha256" \
    "$prior/reader/bin/native-fact-reader" "$prior/writer/target/release/factbind-batch" \
    "$prior/writer/target/release/uor-chat"
  find "$prior/reader/src/crates/uor-r4-tokenizer/src" \
       "$prior/reader/src/crates/uor-r4-discrete/src/conjunction" \
       -type f -print0 |
    LC_ALL=C sort -z |
    xargs -0 sha256sum
  sha256sum "$prior/reader/src/crates/uor-r4-tokenizer/Cargo.toml" \
    "$prior/reader/src/crates/uor-r4-discrete/reader-runtime/Cargo.toml" \
    "$prior/reader/src/crates/uor-r4-discrete/src/reader_runtime.rs"
} > CANDIDATE.sha256
sha256sum --check --quiet CANDIDATE.sha256
sha256sum CANDIDATE.sha256
