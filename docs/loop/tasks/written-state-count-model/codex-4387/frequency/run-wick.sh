#!/usr/bin/env bash
set -euo pipefail
train=/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus/train.tokens.u16
checkpoint=/mnt/plexpool/uor-r4-corpus/runs/20261129-codex-4386-historical.ouoXDWmn/client-inputs/checkpoint.uorbfy04
printf '%s  %s\n' ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670 "$train"   7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8 "$checkpoint" | sha256sum -c -
"${RUSTC:-$HOME/.cargo/bin/rustc}" --edition=2021 -D warnings -O verify.rs -o verify
( set -o noclobber; ./verify "$train" "$checkpoint" > permutation.u16le )
sha256sum trainer_functions.rs verify.rs permutation.u16le
