# Restore and regrade the native question-to-source fit

[codex] The private packet preserves one canonical copy of the byte-identical portable and CUDA raw states, both capture receipts, the fit questions and schedule, gates from both passes, step logs, cold predictions, timing and scores. Wick additionally retains both original backend files and the complete returned rentals. The 52-member packet is 27,860,379 compressed bytes. [Immutable revision and verification hashes](evidence/restore.json)

```bash
set -euo pipefail
unit=$(realpath docs/loop/tasks/end-to-end-integration/codex-4383)
receipt="$unit/evidence/restore.json"
root=$(mktemp -d)
cd "$root"
key=$(jq -er .path "$receipt")
hf download --repo-type dataset --revision "$(jq -er .revision "$receipt")" --local-dir hub "$(jq -er .repository "$receipt")" "$key"
echo "$(jq -er .archive_sha256 "$receipt")  hub/$key" | sha256sum --strict -c -
mkdir packet
zstd -dc "hub/$key" | tar -xf - -C packet
cd packet
echo "$(jq -er .members_sha256 "$receipt")  packet.sha256" | sha256sum --strict -c -
sha256sum --strict --status -c packet.sha256
jq -ne --slurpfile pairs intake-grade/fit-rows.jsonl --slurpfile truth intake-grade/questions.jsonl \
  --slurpfile inputs intake-fit/fit-inputs.jsonl --slurpfile pred scores/predictions.jsonl \
  -f "$unit/score/score.jq" | cmp - "$unit/evidence/source-starts.json"
bash "$unit/score/strata.sh" intake-grade intake-fit fit-schedule.jsonl fit/frozen.jsonl fit/aligned.jsonl fit/exchanged.jsonl | cmp - "$unit/evidence/train-strata.json"
jq -ne --slurpfile schedule fit-schedule.jsonl --slurpfile steps fit/fitted/fit-steps.jsonl \
  --argjson manifest "$(cat fit/fitted/fit.json)" -f "$unit/score/updates.jq" | cmp - "$unit/evidence/updates.json"
```
