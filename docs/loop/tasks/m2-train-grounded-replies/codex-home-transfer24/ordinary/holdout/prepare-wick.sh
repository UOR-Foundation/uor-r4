#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
out=$(realpath -m "${1:?new panel directory on Wick}")
runs=/mnt/plexpool/uor-r4-corpus/runs
parent=$runs/20261124-codex-thirdjobaction/capture
old=$runs/20261124-codex-factbind/capture
mkdir "$out"
cd "$out"
mkdir roles regress build roles/scripts regress/scripts
cp "$parent/frozen-inputs.sha256" fixed.sha256
sha256sum --strict --quiet -c fixed.sha256
mapfile -t fixed < <(awk '{print $2}' fixed.sha256)
jq -ef "$recipe/design.jq" "$recipe/values.json" > design.json
jq -e 'length==64 and (map(.id)|unique|length)==64 and (map(.turns[1])|unique|length)==64
   and (group_by(.pair)|length==32 and all(.[];length==2 and (map(.role)|sort)==["home","job"] and (map(.text)|unique|length)==2))' design.json >/dev/null
cp "$parent"/{Cargo.toml,Cargo.lock} build/
cp "$recipe/targets.rs" build/main.rs
(cd build && PATH="$HOME/.cargo/bin:$PATH" cargo build --quiet --release --locked --offline)
build/target/release/post-home-ordinary-capture "${fixed[2]}" design.json > roles/reference.json
make_scripts() {
  local dir=$1
  jq -cr '.[]|[.id,({schema:"uor-r4.chat-script/1",turns:[.turns[]|{user:.}]}|tojson)]|@tsv' "$dir/reference.json" |
  while IFS=$'\t' read -r id script; do echo "$script" > "$dir/scripts/$id.json"; done
}
make_scripts roles
for cohort in prior current; do
  cap="$old"
  if test "$cohort" = current; then cap="$old/bridge"; fi
  jq --arg cohort "$cohort" --slurpfile scripts "$cap/manifest.json" '
    ($scripts[0]|INDEX(.id)) as $s | [.rows[] | select(.answerable and .reached and .stock_stop=="eos" and .expected==.stock_reply)
    | . as $r | {id:($cohort+"-"+.id),pair:($cohort+"-"+.pair),role,turns:$s[$r.id].turns,expected:.expected,cohort:$cohort}]' "$cap/reference.json" > "regress/$cohort.json"
done
jq -s 'add' regress/{prior,current}.json > regress/reference.json
jq -en --slurpfile a regress/prior.json --slurpfile b regress/current.json '($a[0]|length)==4 and ($b[0]|length)==12' >/dev/null
make_scripts regress
jq -r '.[][]' "$recipe/values.json" | sort -u > values.txt
jq -Rs 'split("\n")|map(select(length>0)|{id:.,cohort:"value",turns:[.,.]})' values.txt > values.input.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" values.input.json > values.train.json
"${fixed[4]}" "${fixed[2]}" "${fixed[3]}" design.json > roles.train.json
jq -e '.new_full_utterances_per_row_first_then_second.value==[8,8]' values.train.json >/dev/null
jq -e '.new_full_utterances_per_row_first_then_second.roles[1]==64' roles.train.json >/dev/null
# The previous inventory includes all earlier experiments. Add the immediate predecessor's two-turn set.
sha256sum --quiet --strict -c "$parent/prior-manifests.sha256"
{ cat "$parent/prior-turns.txt"; jq -r '.[].turns[]' "$parent/primary/manifest.json"; } > earlier-turns.txt
if rg -iF -f values.txt earlier-turns.txt; then exit 1; else test "$?" = 1; fi
jq -r '.[].turns[1]' design.json > second-turns.txt
if rg -Fx -f second-turns.txt earlier-turns.txt; then exit 1; else test "$?" = 1; fi
date -u +%FT%TZ > freeze.utc
sha256sum "$recipe"/{design.jq,values.json,targets.rs,grade.jq,summarize.jq,registration.md,fit-wick.sh,run-wick.sh,prepare-wick.sh,transfer-wick.sh} \
  roles/reference.json regress/reference.json roles/scripts/*.json regress/scripts/*.json \
  design.json fixed.sha256 roles.train.json values.train.json freeze.utc > freeze.sha256
sha256sum --quiet --strict -c freeze.sha256
