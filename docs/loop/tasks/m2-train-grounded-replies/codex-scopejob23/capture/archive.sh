#!/usr/bin/env bash
set -euo pipefail
umask 077

capture=$(realpath "${1:?usage: archive.sh CAPTURE_ROOT}")
root=$(dirname "$capture")
recipe="$root/capture-recipe"
archive="$root/capture-archive"
mkdir "$recipe" "$archive"

(
    cd "$capture"
    awk '$2 ~ /^(tool\/|README\.md$|archive\.sh$|collect\.sh$|design\.jq$|readback\.jq$)/' BLIND.sha256 > "$recipe/recipe-files.sha256"
    sha256sum -c "$recipe/recipe-files.sha256" >/dev/null
    awk '{print $2}' "$recipe/recipe-files.sha256" | tar -czf "$recipe/recipe.tar.gz" -T -
    {
        find . -maxdepth 1 -mindepth 1 ! -name novelty-git ! -name owned-capture-target -printf '%P\0'
        printf '%s\0' owned-capture-target/release/third-period-ordinary-capture
    } | sort -z | tar -czf "$archive/capture.tar.gz" --null -T -
)

(
    cd "$recipe"
    tar -xzf recipe.tar.gz
    sha256sum -c recipe-files.sha256 > recipe-readback.txt
    sha256sum recipe.tar.gz recipe-files.sha256 recipe-readback.txt > RECIPE.sha256
    chmod -R a-w .
)

(
    cd "$archive"
    mkdir readback
    tar -xzf capture.tar.gz -C readback
    (
        cd readback
        sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 REFERENCES.sha256 ORDINARY.sha256
    ) > archive-readback.txt
    cmp "$capture/CAPTURE.sha256" readback/CAPTURE.sha256
    sha256sum capture.tar.gz archive-readback.txt readback/CAPTURE.sha256 > ARCHIVE.sha256
    chmod -R a-w .
)
