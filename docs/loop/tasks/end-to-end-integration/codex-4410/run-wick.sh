#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: run-wick.sh GO GO_SHA FIT FIT_SHA NEW_RUN' >&2; exit 2; }
g=$1; fit=$3; out=$5
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$g"; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$g"; }
check(){ jq -er '.pins[]|.sha256+"  "+.path' "$g" | sha256sum --strict --quiet -c -; }
[[ $(sha "$g") == "$2" && $(sha "$fit") == "$4" && $(sha "$0") == "$(pin runner)" ]]
[[ $(jq -er .schema "$g") == uor-r4.4410-credit-go/1 ]]
rg -Fx "GO SHA-256 $2" "$fit" >/dev/null
rg -Fx "ORDER SHA-256 $(pin order)" "$fit" >/dev/null
rg -Fx 'Disposition: PASS for the 4410 source-credit trace.' "$fit" >/dev/null
check
(cd "$(dirname "$(path panel_manifest)")"; sha256sum --quiet --strict -c "$(path panel_manifest)")
jq -e '(.rows|length)==3 and (.rows[0:2]|all(.[];.outcome.b.omission_changes_full_update|all(.>0))) and (.rows[2].outcome.full_update|all(.==0))' "$(path optimizer_source_control)" >/dev/null
jq -e '.zero_unchanged and .stock_gradient_equivalence and (.changed|all(.>0))' "$(path optimizer_plant)" >/dev/null
jq -e '(.rows|length)==3 and (.rows|all(.[];.observer_matches_stock and .token_gradient_conservation and .rust_full_gradient_diff_words==0))' "$(path finite)" >/dev/null
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
mkdir "$out"; date -u +%FT%TZ > "$out/STARTED"
done_run(){ rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"; }
trap done_run EXIT
sha256sum "$g" "$fit" > "$out/authorization.sha256"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
for cohort in train fixed; do
    input=$(path "$cohort"); dir="$out/$cohort"; echo "$(date -u +%FT%TZ) observe $cohort"
    "$(path device)" observe "$(path parent)" "$input" "$dir"
    rows=36; if [[ $cohort == fixed ]]; then rows=12; fi
    jq -e --arg insha "$(pin "$cohort")" --arg obs "$(pin observer_cubin)" --arg stock "$(pin stock_cubin)" --arg driver "$(pin device)" --argjson n "$rows" '
        .probe_input_sha256==$insha and .observer_cubin_sha256==$obs and .stock_cubin_sha256==$stock and .executable_sha256==$driver and
        .stock_weights_and_optimizer_moments_unchanged and (.rows|length)==$n and
        (.rows|all(.[];.observer_matches_stock and .token_gradient_conservation and .supervised==1))' "$dir/summary.json" >/dev/null
    jq -cs --slurpfile source "$input" 'map(.probe)==$source' "$dir/rows.jsonl" | rg -Fx true >/dev/null
    echo "$(date -u +%FT%TZ) optimizer $cohort"
    "$(path optimizer)" analyze "$(path parent)" "$input" "$dir" > "$dir/omission.json"
    jq -e --arg pin "$(pin "$cohort")" --argjson n "$rows" '.probes_sha256==$pin and (.rows|length)==$n' "$dir/omission.json" >/dev/null
done
check
(cd "$out"; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > "../$(basename "$out")-members.sha256")
(cd "$out"; sha256sum --strict --quiet -c "../$(basename "$out")-members.sha256")
sha256sum "$out/../$(basename "$out")-members.sha256" > "$out/SEALED"
