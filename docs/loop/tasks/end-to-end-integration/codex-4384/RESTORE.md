# Restore and regrade the physical source ranks

[codex] The private packet preserves the three physical rank streams, device and timing receipts, the released GO and inputs, the reader and CUDA cubins, and the grader, graded pair ranks, summary and credit. The 36-member packet is 28,424,799 compressed bytes. The replay uses the original pinned #4383 question-to-source capture and the deterministic host grader. [Immutable revision and verification hashes](evidence/restore.json)

Run from this repository on x86-64 Linux with a compatible glibc and an authenticated Hugging Face CLI.

```bash
set -euo pipefail
unit=$(realpath docs/loop/tasks/end-to-end-integration/codex-4384)
receipt="$unit/evidence/restore.json"
control="$unit/../codex-4383/evidence/restore.json"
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
  )
}

restore "$control" "$root/control"
restore "$receipt" "$root/source-ranks"
packet="$root/source-ranks"
bash "$unit/run/grade.sh" "$packet/phase" "$root/control" "$packet/grader" "$root/grade"
cmp "$packet/graded/summary.json" "$root/grade/graded/summary.json"
cmp "$packet/graded/pair-ranks.jsonl" "$root/grade/graded/pair-ranks.jsonl"
cmp "$packet/credit.json" "$root/grade/credit.json"
echo "$(jq -er .ranks_sha256 "$receipt")  $root/grade/ranks.jsonl" | sha256sum --strict -c -
```
