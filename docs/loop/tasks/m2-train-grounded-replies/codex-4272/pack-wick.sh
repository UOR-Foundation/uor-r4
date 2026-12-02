#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick experiment root}")
fit=$(realpath "${2:?verified GPU fit directory}")
out=$(realpath -m "${3:?new model directory}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$run")" = zfs
input="$run/input"
(cd "$input" && sha256sum --strict --quiet -c files.sha256 train.sha256 signed.sha256)
mkdir "$out"
for method in independent joint; do
    mkdir "$out/$method"
    for fold in {0..8}; do
        points="$fit/$method/fold-$fold-banks.json"
        [[ $fold != 8 ]] || points="$fit/$method/banks.json"
        config="$out/$method/fold-$fold-procedure.json"
        jq -n --arg arm "$method" --argjson fold "$fold" --arg trainer "$(sha256sum "$input/joint-device"|cut -d' ' -f1)" --arg pairs "$(sha256sum "$input/pairs.tsv"|cut -d' ' -f1)" '{method:$arm,fold:$fold,device:$trainer,pair_index:$pairs}' > "$config"
        model="$out/$method/fold-$fold"
        "$input/window-bridge" pack-fold "$fold" "$input/parent.d11" "$input/prior-joint.d11" "$input/tokenizer.json" "$input/route-map.json" "$input/previous.d11" "$input/teacher.jsonl" "$points" "$fit/$method/ending.json" "$config" "$model"
        (cd "$model" && sha256sum ordered-all.{d11,reader} config.json manifest.json > models.sha256)
        jq -ce --arg arm "$method" --argjson fold "$fold" 'select(length==1)|.[0]|select(.arm=="ordered-all")|. + {method:$arm,fold:$fold}' "$model/manifest.json" >> "$out/arms.jsonl"
    done
done
jq -se 'select(length==18 and ([.[].bytes]|unique|length)==1)' "$out/arms.jsonl" > "$out/manifest.json"
(cd "$out" && find . -maxdepth 3 -mindepth 3 -name models.sha256 -print0 | sort -z | xargs -0 sha256sum > models.sha256 && sha256sum manifest.json >> models.sha256)
