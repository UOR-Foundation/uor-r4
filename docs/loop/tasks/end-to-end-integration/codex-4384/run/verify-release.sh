#!/usr/bin/env bash
# Use a sealed input directory, with a stub for every device probe.
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: verify-release.sh LAUNCHER INPUTS FRESH_SCRATCH' >&2; exit 64; }
runner=$(realpath -e "$1")
inputs=$(realpath -e "$2")
mkdir "$3"
cd "$3"
scratch=$PWD
mkdir bin
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
authorized=GPU-11111111-1111-1111-1111-111111111111
other=GPU-22222222-2222-2222-2222-222222222222
jq -n --arg dev "$authorized" --arg script "$(sha "$runner")" --arg members "$(sha "$inputs/members.sha256")" \
  --arg fit "$(sha "$inputs/FIT.md")" --arg sheet "$(sha "$inputs/SHEET.md")" \
  --arg elf "$(sha "$inputs/source-rank")" --arg cubin "$(sha "$inputs/rank.cubin")" \
  '{lab:"codex",unit:4384,decision:"frozen-fit-rank-only",gpu_uuid:$dev,script_sha256:$script,
    members_sha256:$members,review_sha256:$fit,sheet_sha256:$sheet,reader_sha256:$elf,rank_cubin_sha256:$cubin}' > GO.json
cat > bin/hostname <<'HOST'
#!/usr/bin/env bash
echo finite-runner-check
HOST
export RANK_REALPATH
RANK_REALPATH=$(command -v realpath)
cat > bin/realpath <<'RESOLVE'
#!/usr/bin/env bash
if [[ $1 == -m ]]; then echo "$2" >> "$RANK_RESOLVES"; fi
exec "$RANK_REALPATH" "$@"
RESOLVE
cat > bin/nvidia-smi <<'PROBE'
#!/usr/bin/env bash
echo "$*" >> "$RANK_PROBES"
exit 89
PROBE
chmod +x bin/*
export PATH="$scratch/bin:$PATH" RANK_RESOLVES="$scratch/resolves" RANK_PROBES="$scratch/probes"
if bash "$runner" "$inputs" GO.json "$(sha GO.json)" "$other" refused; then exit 1; fi
[[ ! -e resolves && ! -e probes && ! -e refused ]]
rc=0
bash "$runner" "$inputs" GO.json "$(sha GO.json)" "$authorized" matched || rc=$?
[[ $rc == 89 && $(cat resolves) == matched && $(wc -l < probes) -eq 1 ]]
grep -F -- "-i $authorized " probes > /dev/null
echo 'wrong UUID refused before destination or device access; correct UUID reached the single stub probe'
