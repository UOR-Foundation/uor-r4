#!/usr/bin/env bash
# Exercise both release choices with a device probe that stops before CUDA.
set -euo pipefail
[[ $# == 1 ]]
launcher=$(realpath -e "$(dirname "$0")/capture.sh")
mkdir "$1"
cd "$1"
scratch=$PWD
mkdir inputs bin
echo sheet > inputs/SHEET.md
echo review > inputs/FIT.md
sha(){ sha256sum "$1" | cut -d' ' -f1; }
(cd inputs && sha256sum SHEET.md FIT.md > members.sha256)
approved=GPU-11111111-1111-1111-1111-111111111111
other=GPU-22222222-2222-2222-2222-222222222222
jq -n --arg gpu "$approved" --arg launcher "$(sha "$launcher")" --arg bundle "$(sha inputs/members.sha256)" \
 --arg sheet "$(sha inputs/SHEET.md)" --arg fit "$(sha inputs/FIT.md)" \
 '{unit:4383,lab:"codex",decision:"capture-fit-only",gpu_uuid:$gpu,script_sha256:$launcher,
   bundle_members_sha256:$bundle,sheet_sha256:$sheet,fit_review_sha256:$fit}' > GO.json
cat > bin/nvidia-smi <<'PROBE'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$CAPTURE_FINITE_PROBES"
exit 89
PROBE
# A non-Wick hostname keeps the finite fixture independent of the shared lease.
cat > bin/hostname <<'HOST'
#!/usr/bin/env bash
echo capture-fixture
HOST
export CAPTURE_REALPATH
CAPTURE_REALPATH=$(command -v realpath)
cat > bin/realpath <<'RESOLVE'
#!/usr/bin/env bash
if [[ $1 == -m ]]; then printf '%s\n' "$2" >> "$CAPTURE_FINITE_RESOLVES"; fi
exec "$CAPTURE_REALPATH" "$@"
RESOLVE
chmod +x bin/nvidia-smi bin/hostname bin/realpath
export PATH="$scratch/bin:$PATH" CAPTURE_FINITE_PROBES="$scratch/probes" CAPTURE_FINITE_RESOLVES="$scratch/resolves"
if bash "$launcher" inputs GO.json "$(sha GO.json)" "$other" wrong; then exit 1; fi
[[ ! -e wrong && ! -e probes && ! -e resolves ]]
status=0
bash "$launcher" inputs GO.json "$(sha GO.json)" "$approved" matched || status=$?
[[ $status == 89 && -s probes && $(cat resolves) == matched ]]
grep -F -- "-i $approved " probes >/dev/null
echo 'wrong UUID refused before output and device access; released UUID reached the finite probe'
