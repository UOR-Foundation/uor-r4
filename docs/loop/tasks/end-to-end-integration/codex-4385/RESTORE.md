# Restore and regrade the native paired source fit

[codex] The private archive preserves the complete returned phase, including raw inputs, device receipts, measurements and result manifests. It also contains the grader, its sealed input packet and the graded outputs. The [restore receipt](evidence/restore.json) records the immutable Hub revision, checksums and Wick replay.

Run from this repository on x86-64 Linux with a compatible glibc and an authenticated Hugging Face CLI.

```bash
set -euo pipefail
unit=$(realpath docs/loop/tasks/end-to-end-integration/codex-4385)
control_unit="$unit/../codex-4383"
history_unit="$unit/../codex-4384"
root=$(mktemp -d)

restore() {
  local record=$1 destination=$2 key archive
  key=$(jq -er .path "$record")
  hf download --repo-type dataset --revision "$(jq -er .revision "$record")" \
    --force-download --local-dir "$root/hub" "$(jq -er .repository "$record")" "$key"
  archive="$root/hub/$key"
  echo "$(jq -er .archive_sha256 "$record")  $archive" | sha256sum --strict -c -
  mkdir "$destination"
  zstd -dc "$archive" | tar -xf - -C "$destination"
  (
    cd "$destination"
    echo "$(jq -er .members_sha256 "$record")  packet.sha256" | sha256sum --strict -c -
    sha256sum --strict --status -c packet.sha256
    test "$(find . -type f ! -path ./packet.sha256 | wc -l)" -eq "$(jq -er .members "$record")"
  )
}

restore "$control_unit/evidence/restore.json" "$root/control"
restore "$history_unit/evidence/restore.json" "$root/history"
restore "$unit/evidence/restore.json" "$root/fit"

bash "$history_unit/run/grade.sh" "$root/history/phase" "$root/control" \
  "$root/history/grader" "$root/history-regrade"
echo "$(jq -er .ranks_sha256 "$history_unit/evidence/restore.json")  $root/history-regrade/ranks.jsonl" |
  sha256sum --strict -c -

bash "$unit/run/grade.sh" "$root/fit/phase" "$root/control" \
  "$root/history-regrade/ranks.jsonl" "$root/fit/grader" "$root/regrade" "$unit"
diff -r "$root/fit/grade-input" "$root/regrade/packet"
diff -r "$root/fit/graded" "$root/regrade/graded"
```
