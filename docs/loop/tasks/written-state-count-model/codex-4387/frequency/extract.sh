#!/usr/bin/env bash
set -euo pipefail
[[ $# == 1 && -d "$1" ]]
trainer=0e74766ca27b7495cc4199dfa91c26925abeb60d
git show "$trainer:docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/main.rs" |
    awk '/^fn compute_train_token_counts\(/ { emit=1; ++matched } emit { print } emit && /^}/ { emit=0 } END { if (matched != 1 || emit) exit 1 }'     > "$1/trainer_functions.rs"
git show "$trainer:crates/uor-r4-native-vector/src/butterfly_rotor_v3.rs" |
    awk '/^pub fn build_frequency_sorted_vocab_perm\(/ { emit=1; ++matched } emit { print } emit && /^}/ { emit=0 } END { if (matched != 1 || emit) exit 1 }'     >> "$1/trainer_functions.rs"
