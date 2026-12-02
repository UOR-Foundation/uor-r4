# Wick capture for comparison ownership

The Codex #2030 serving diagnostic uses the pinned protocol 2 stock client and the fixed D11 integer artifact. Each of the 752 cases starts in a fresh client process and sends two ordinary user turns. The stock first reply must reach EOS. The verifier checks that the actual first prompt and reply through EOS are the exact prefix of the second prompt, and that all rows in each block have identical source entry addresses and first-turn history.

## Panel

The 576 bound rows cross eight source and history blocks, three wording carriers, two comparisons, three targets, two signed actions, and two clause positions. Each comparison pair holds fixed the target, action, placement, source, opening order, terminal, and history. The 96 target-one pairs distinguish equality from a lower bound after the opening writes its two authenticated sentences.

The familiar carrier uses `exactly` and `at least`. The two held carriers use `equal in length to` / `no shorter than` with `initial section`, and `alone` / `no fewer than` with `introduction`. Both `repeat` and `do not repeat` appear with each carrier, relation, and target. Thirty-two prohibition controls add `and the rule never permits duplication` inside the held qualifier. Thirty-two unsafe double-negative controls add `and the rule is never not final` in the same position. The remaining controls cover an unbound job referent, a missing target, an unsupported comparison, a different opening referent, no pending command, and opposing applicable commands.

The neutral sentence in addressed cases repeats the literal referent and comparison words. It contains no action. The control moves each address to that separate sentence while preserving the word sequence and supplied schema. The grade labels mark the comparator's internal `no` separately from the independent qualifier negations.

## Files on Wick

The realized capture is under `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-cmpowner/capture`.

- `home-writer-input.json` is the strict packet with the installed writer's two form numbers and six per-case fields `id`, `prompt`, `ordinary_reply`, `role`, `job_entry_start`, and `home_entry_start`.
- `manifest.json`, `relative-conditions.json`, and `reference-final.json` pin the designed rows, literal source spans and independent references before ordinary collection. References contain full through-EOS gold when determinate. The exact authenticated opening is recorded on every row, including the controls with null gold.
- `conditions.json` binds the original labels to absolute addresses and records both clause slots in prompt order. `source-spans.json` binds the declarations to their original prompt tokens. `reference-with-history.json` carries the literal prefix and gold together with the observed stock history.
- `primary-addresses.jsonl` preserves the predecessor format `{id,start,end}` with the period token at the exclusive end. Each of `correct-addresses.jsonl` and `wrong-addresses.jsonl` is ordered by strict packet ID and carries only `{id,referent,relation}`. An address is an absolute half-open prompt token range `{start,end}`. Both address fields are null on absence, unsupported comparison, other referent, and conflict cases. A duplicate literal at the wrong address was verified against the original token stream and lies outside the primary clause.

The recipe reuses the ordinary capture and physical replay checks from `codex-predtuple23/capture`. In a fresh unscored Wick root, run `bash collect.sh prepare`, `bash collect.sh seal`, `bash collect.sh collect`, and `bash collect.sh readback`. The `BLIND.sha256` check runs before invoking the client. `STOCK.sha256` binds raw transcripts, exits, and chronology. `CAPTURE.sha256` binds the strict packet, authenticated references, and all three address manifests through their individual digest lists. The readback verifies the full chain and makes the capture tree read-only.

The first draft reused the declaration value `slate lodge` from an earlier panel. The novelty check stopped before ordinary collection. Wick retains that draft and overlap receipt in `capture-pilot/preseal-attempt-01`. The pilot replaced the value with `slate courtyard` and was collected and sealed. Its held B prohibition and double-negative clauses had a subject-verb agreement error. Before scored dispatch, the final capture added the explicit subject `the rule` to both suffixes and collected the full panel again.

The dated prior manifest check covers 53,328 earlier Codex rows. It excludes the same diagnostic's unscored pilot. The pinned training stream check covers the final declarations, full turns, and held qualifiers. `compare-pilot.sh` verifies both captures and checks that only the 64 genuine qualifier controls changed.

The final blind seal was recorded at 15:23:51 UTC. Ordinary capture ran from 15:23:52 to 15:25:26 UTC on 23 November 2026. The readback verified 752 strict rows and eight unchanged source and history blocks. Each first reply reached EOS. The second replies reached EOS in 287 rows and the 48-token cap in 465 rows. All 1,504 declaration entries merged the leading space into the first value token. The pilot comparison verified that 688 unchanged rows reproduced both their strict packets and the raw transcripts byte for byte.
