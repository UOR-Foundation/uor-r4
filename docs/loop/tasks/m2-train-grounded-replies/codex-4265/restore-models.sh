#!/usr/bin/env bash
# Compact artifacts contain the exact carrier prefixes. Both share the signed parent suffix.
set -euo pipefail
mode=${1:?pack or restore}
parent=$(realpath "${2:?parent D11}")
src=$(realpath "${3:?directory of fitted artifacts or prefixes}")
dest=$(realpath -m "${4:?new destination}")
mkdir "$dest"
case "$mode" in
pack)
    (cd "$src" && sha256sum token.d11 joint.d11 token.reader joint.reader) > "$dest/models.sha256"
    for arm in token joint; do
        bytes=$(stat -c%s "$src/$arm.d11")
        original=$(stat -c%s "$parent")
        test "$bytes" -gt "$original"
        prefix=$((bytes-original))
        cmp "$parent" <(tail -c "$original" "$src/$arm.d11")
        head -c "$prefix" "$src/$arm.d11" > "$dest/$arm.prefix"
        cp "$src/$arm.reader" "$dest/"
    done
    sha256sum "$parent" | cut -d' ' -f1 > "$dest/parent-sha256.txt"
    (cd "$dest" && sha256sum *.prefix *.reader models.sha256 parent-sha256.txt > prefixes.sha256)
    ;;
restore)
    (cd "$src" && sha256sum --strict --quiet -c prefixes.sha256)
    test "$(sha256sum "$parent" | cut -d' ' -f1)" = "$(cat "$src/parent-sha256.txt")"
    for arm in token joint; do
        cat "$src/$arm.prefix" "$parent" > "$dest/$arm.d11"
        cp "$src/$arm.reader" "$dest/"
    done
    (cd "$dest" && sha256sum --strict --quiet -c "$src/models.sha256")
    ;;
*) exit 2 ;;
esac
