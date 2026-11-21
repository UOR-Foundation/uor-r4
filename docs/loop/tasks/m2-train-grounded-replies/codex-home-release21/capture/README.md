# Ordinary Wick capture for home persistence and release

The panel contains 64 matched triplets and 192 conversations. Each of eight value pairs occurs in both job and home assignments, with four wording families in each assignment. The stop and continue instructions reuse the four prior wordings verbatim with new values. The extend version adds one instruction to repeat the first job sentence exactly as the third sentence. Every triplet has identical job and home assertions and the same final question in all three versions. [Triplet coverage](triplet-check.json)

The references end after the job, after the home, or after the repeated job, according to the request. All 192 references fit within the frozen 48-token cap. With EOS counted, stop requires 7–9 tokens, continue 14–17, and extend 20–25. [Reference lengths](reference-cap-check.json)

The pinned TRAIN stream has zero bare or leading-space token-sequence occurrences of the 208 distinct complete user turns and 16 value strings. The prior-panel comparison found zero shared IDs, complete turns, or values in 544 rows from the release, remaining-request, retry, and home-entry captures. The tracked documentation manifest scan also found zero literal matches for the same values and complete turns. [TRAIN turns](train-overlap.json) · [TRAIN values](train-value-overlap.json) · [Prior captures](old-capture-overlap.json) · [Manifest scan scope](novelty-scan-paths.txt)

Each script ran in a fresh stock integer client on Wick with literal-role protocol 2 and a 48-token cap per reply. The second prompt carries the actual first assistant tokens through EOS. The capture checker compares that full history across each job assignment and records ordinary EOS and capped replies. [Reachability](reachability.json) · [Packed records](records.jsonl)

All 192 stock processes exited zero and reached their second question after first-assistant EOS. Ordinary second replies ended in EOS for 57 stop, 50 continue, and 50 extend cases. The rest hit the cap. The separator shares its token with the first value bytes in all job and home source spans in this capture.

## Source spans and writer packets

The original source checker binds the first job entry to the separator, value, and period in the original user message. The home-source checker verifies the full captured current-user suffix against the literal-role encoder after the first assistant's actual EOS. It then finds the unique home assertion in that suffix and verifies token slices for the separator, value, and following period. [Job verification](source-check.json) · [Home verification](home-source-check.json) · [Home source spans](home-source-spans.json)

The original writer packet uses the same five row fields as prior captures. The home writer packet adds only the separator-inclusive `home_entry_start`. The prompt and ordinary reply stay byte-for-byte identical as JSON values, and both packets retain opaque BLAKE3 ID order. Endpoints, lengths, intents, and reference text remain in the validation and grading files. [Original packet](writer-input.json) · [Home packet](home-writer-input.json) · [Projection check](home-writer-schema-check.json)

## Replay

The Wick root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-home-release-factorial/capture`. Use a fresh output directory and the [prior collection recipe](../../codex-home21/capture/README.md) with this directory's [tool](tool), the binary `home-release-ordinary-capture`, and an expected count of 192. Before invoking capture mode, check the reference token counts emitted by prepare mode and seal the scripts, manifests, binary, and input verification. Pack the ordinary transcripts, verify the job entry with `check-job-source --entry`, and derive the extended packet using `home-source-entry` and the projection recipe. Both raw transcripts and the invocation outputs remain on Wick. The packed records were unpacked and compared byte for byte against the raw outputs before the output seal. [Input seal](PRESEAL.sha256) · [Output seal](CAPTURE.sha256)
