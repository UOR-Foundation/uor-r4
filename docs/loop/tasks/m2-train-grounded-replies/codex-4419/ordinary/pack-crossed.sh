#!/usr/bin/env bash
set -euo pipefail
umask 077

runs=/mnt/plexpool/uor-r4-corpus/runs
parent="$runs/codex-4418-writer-run-pod63229579-v6"
out=$(realpath "${1:?empty Wick bundle stage}")
[[ "$out" == "$runs"/codex-4419-crossed-bundles.* && -z $(ls -A "$out") ]]
state=368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778
tokenizer=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
fit_seal=e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07
echo "$fit_seal  $parent/members.sha256" | sha256sum --strict --status -c -
(cd "$parent" && sha256sum --strict --status -c members.sha256)

mode_byte() {
  case "$1" in
    masked) printf '\000' ;;
    exposed) printf '\001' ;;
  esac
}
validate() {
  local bundle=$1 mode=$2
  [[ $(wc -c < "$bundle") == 66160 ]] &&
  cmp -s <(head -c 72 "$bundle") <(printf 'UORPW001'; printf '%s%s' "$state" "$tokenizer" | xxd -r -p) &&
  cmp -s <(dd if="$bundle" iflag=skip_bytes,count_bytes skip=72 count=8 status=none) <(mode_byte "$mode"; head -c 7 /dev/zero) &&
  cmp -s <(tail -c 32 "$bundle") <(head -c 66128 "$bundle" | openssl dgst -sha256 -binary)
}
compare_pair() {
  local src=$1 child=$2 pinned_digest=$3 train=$4 serve=$5
  echo "$pinned_digest  $src" | sha256sum --strict --status -c - &&
  validate "$src" "$train" &&
  validate "$child" "$serve" &&
  cmp -s <(head -c 72 "$src") <(head -c 72 "$child") &&
  cmp -s <(dd if="$src" iflag=skip_bytes,count_bytes skip=73 count=66055 status=none) \
         <(dd if="$child" iflag=skip_bytes,count_bytes skip=73 count=66055 status=none) &&
  ! cmp -s <(tail -c 32 "$src") <(tail -c 32 "$child")
}

mkdir "$out/bundles"
while read -r seed train serve digest; do
  src="$parent/$seed-$train.uorpw"
  path="$out/bundles/$seed-train-$train-serve-$serve.uorpw"
  echo "$digest  $src" | sha256sum --strict --status -c -
  validate "$src" "$train"
  { head -c 72 "$src"; mode_byte "$serve"; dd if="$src" iflag=skip_bytes,count_bytes skip=73 count=66055 status=none; } > "$path"
  head -c 66128 "$path" | sha256sum | cut -d' ' -f1 | xxd -r -p >> "$path"
  compare_pair "$src" "$path" "$digest" "$train" "$serve"
  if compare_pair "$parent/$((883201 - seed))-$train.uorpw" "$path" "$digest" "$train" "$serve"; then
    printf 'Wrong seed parent accepted for %s\n' "$path" >&2
    exit 1
  fi
  sha=$(sha256sum "$path" | cut -d' ' -f1)
  reader=$(dd if="$path" iflag=skip_bytes,count_bytes skip=80 count=65536 status=none | sha256sum | cut -d' ' -f1)
  writer=$(dd if="$path" iflag=skip_bytes,count_bytes skip=65616 count=512 status=none | sha256sum | cut -d' ' -f1)
  weights=$(dd if="$path" iflag=skip_bytes,count_bytes skip=80 count=66048 status=none | sha256sum | cut -d' ' -f1)
  jq -cn --argjson seed "$seed" --arg train "$train" --arg serve "$serve" --arg path "$path" \
     --arg sha "$sha" --arg parent "$src" --arg digest "$digest" --arg weights "$weights" \
     --arg reader "$reader" --arg writer "$writer" \
     '{seed:$seed,train_arm:$train,serve_mode:$serve,path:$path,sha256:$sha,parent_path:$parent,parent_bundle_sha256:$digest,
       weights_sha256:$weights,reader_weights_sha256:$reader,writer_weights_sha256:$writer,wrong_seed_parent:"REFUSED"}'
done <<'PARENTS' | jq -s --arg sha "$fit_seal" \
  '{schema:"uor-r4.4419-crossed-bundles/1",physical_fit_members_sha256:$sha,
    bytes:66160,changed_prefix_offsets:[72],trailer_offset:66128,
    reader_words:32768,writer_words:256,model_calls:0,gpu_calls:0,bundles:.}' > "$out/bundles.json"
441600 masked exposed 05e1732d8a188b4be2b764ca389d67047438951f57eb2be3c7afb4586c9bd710
441600 exposed masked 85cfbbc54ba4f8742023909467cf1181d12796e415a56fe67813ef4f07c0e843
441601 masked exposed de76141392593c352cc49e3a4dae284cc029aca0d90e3be4b267023cd873455f
441601 exposed masked 6ac669b40047d64eed87cb82194b98ac351a3bb16c96cbd54b1b7849ef1ffbf6
PARENTS
cp "$0" "$out/pack-crossed.sh"
(cd "$out" && sha256sum pack-crossed.sh bundles.json bundles/*.uorpw > members.sha256 && sha256sum --strict --status -c members.sha256 && sha256sum members.sha256)
