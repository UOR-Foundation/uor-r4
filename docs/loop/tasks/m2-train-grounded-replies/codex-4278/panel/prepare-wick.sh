#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
new=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$new/panel-input/predecessor-paths.sh"
on_wick
out=$(realpath -m "${1:?new panel output}")
[[ $out == "$new"/panel-v* && ! -e $out ]]
(cd "$root" && sha256sum --strict --quiet -c "$new/panel-input/inputs.sha256")
check_hash "$codec_sha" "$codec"
check_hash b4038cf76ac0c569dd20381a78378e095127fa6afd205b3750bfda2849bec7a9 "$new/panel-input/resolution.json"
check_hash ec7c050348f3703959ed40d6c04d52a694d1f041b24fd7efec92b7ba2d73cd03 "$panel/SHA256SUMS"
(cd "$panel" && awk '$2 ~ /^\.\/fold-[0-7]\/freeze\.sha256$/ {print; n++} END {exit n!=8}' SHA256SUMS | sha256sum --strict --quiet -c -)
for fold in {0..7}; do
    (cd "$panel/fold-$fold" && sha256sum --strict --quiet -c freeze.sha256)
done
(
    cd "$frozen"
    # The historical controls are the only predecessor frozen cohort read here.
    awk '$2 ~ /^\.\/regress\// {print; n++} END {exit !n}' freeze.sha256 | sha256sum --strict --quiet -c -
)
CARGO_TARGET_DIR="$new/panel-target" cargo build --release --locked --offline --manifest-path "$here/Cargo.toml"
tool="$new/panel-target/release/bound-instruction-panel"
"$tool" prepare "$codec" "$panel" "$root/ordinary-comparison-v1" "$frozen/regress" \
    "$new/panel-input/resolution.json" "$out"
jq -er '.[]|select(.prior_take_unobserved)|.id' "$out/dev/reference.json" > "$out/dev/prior-unobserved-take-ids.txt"
jq -en --slurpfile dev "$out/dev/reference.json" --slurpfile natural "$out/natural/reference.json" \
    --slurpfile regress "$out/regress/reference.json" '
    {
      dev: {rows: ($dev[0]|length),
        takes: ([$dev[0][]|select(.admission=="take")]|length),
        defers: ([$dev[0][]|select(.admission=="defer")]|length),
        prior_unobserved_takes: ([$dev[0][]|select(.prior_take_unobserved)]|length),
        defer_caps: ([$dev[0][]|select(.admission=="defer" and .stock.stop=="max_tokens")]|length)},
      regress: {rows:($regress[0]|length)},
      natural: {
        rows: ($natural[0]|length), colon_free: all($natural[0][];.turns[1]|contains(":")|not),
        strata: ($natural[0]|group_by([.wrapper,.admission,.placement_name,
          .requested_role,.requested_horizon,.role_mentioned_first])|
          map({style:.[0].wrapper,scope:.[0].admission,neutral:.[0].placement_name,
            role:.[0].requested_role,horizon:.[0].requested_horizon,
            first_mentioned:.[0].role_mentioned_first,rows:length}))
      }
    } |
    if .dev=={rows:512,takes:256,defers:256,prior_unobserved_takes:36,defer_caps:100} and
       .regress.rows==16 and .natural.rows==128 and .natural.colon_free and
       (.natural.strata|length)==128 and all(.natural.strata[];.rows==1)
    then . else error("registered enrollment changed") end' > "$out/enrollment.json"
sha256sum "$here/"{Cargo.lock,Cargo.toml,prepare-wick.sh,src/main.rs,src/natural.rs} \
    "$tool" "$codec" "$frozen/regress/reference.json" "$new/panel-input/"{predecessor-paths.sh,inputs.sha256,resolution.json,audit.jq} \
    "$root/ordinary-comparison-v1/"{dev,regress}"/readback.json" "$panel"/fold-*/{freeze.sha256,held/reference.json} > "$out/authority.sha256"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
