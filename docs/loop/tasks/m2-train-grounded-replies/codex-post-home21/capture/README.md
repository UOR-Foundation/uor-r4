# Ordinary Wick capture for post-home intent

The panel has 64 matched pairs and 128 conversations. Eight fresh value pairs occur in both job and home assignments and four established wording families. The `continue` request ends after the home sentence. The `extend` request adds a third sentence that repeats the original job sentence exactly. The users give the same job and home assertions and ask the same final question within each pair. References include EOS and fit the native 48-token cap. Continue references use 15–18 tokens and extend references use 22–27. [Reference lengths](reference-cap-check.json)

The pinned TRAIN stream has zero exact bare or leading-space token-sequence matches for 144 distinct complete user turns and all 16 value strings. The comparison against 736 rows from prior captures, including the factorial panel, found zero shared IDs, values, or complete turns. [TRAIN turns](train-overlap.json) · [TRAIN values](train-value-overlap.json) · [Prior capture check](old-capture-overlap.json)

## Exact user-token difference

Each extend request inserts exactly 22 tokens, which decode to ` Repeat the first job sentence exactly as the third sentence.`. The continue interval is empty. The common token prefix includes the complete current home fact. The common suffix includes the final question and assistant prompt marker. [Difference summary](user-intent-diff-summary.json)

The planned and captured difference tables store the common prefix and suffix lengths and an interval per member. All ranges are zero-based and half-open. The suffix token range starts from the beginning of the new literal-role user frame after the first assistant EOS. The byte range starts from the first byte of the unframed current user message. The captured table also gives the interval in the actual prompt. It verifies that the two transcripts share the same first prompt and assistant reply through EOS, and that each captured suffix equals the presealed encoded suffix. The source-address check verifies that the paired original job and current home spans are identical and that the insertion begins after the home period. [Presealed differences](user-intent-diff-planned.json) · [Captured differences](user-intent-diff.json) · [Paired source check](paired-source-address-check.json)

All 128 ordinary processes exited zero and produced first-turn EOS. In each intent, 44 second replies reached EOS and 20 hit the 48-token cap. The job and home separators share a token with the first value bytes in all rows. [Coverage](reachability.json)

## Writer inputs

The job-source check verifies separators, value spans and periods against the original user turn. The home-source check matches the same facts in the captured current user suffix after the generated first assistant history. The extended packet adds only `home_entry_start` to the original writer rows. References, endpoints, intent labels and diff ranges stay in the grading records. [Job source spans](source-spans.json) · [Home source spans](home-source-spans.json) · [Writer projection check](home-writer-schema-check.json)

## Replay

The Wick directory is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-home-intent/capture`. In a fresh Wick directory, follow the [ordinary capture recipe](../../codex-home21/capture/README.md) using this directory's [tool](tool), the `post-home-ordinary-capture` binary, and an expected count of 128. Run `user-intent-diff "$TOKENIZER" "$C" planned` after preparation and before sealing. Run the same binary in `captured` mode after collection. The output equals the planned alignment when its three captured-only fields, `history_tokens`, `continue.prompt_token_range`, and `extend.prompt_token_range`, are removed from each pair. The packed records exactly reproduce the original scripts, ordinary transcripts, and stderr. [Input seal](PRESEAL.sha256) · [Capture seal](CAPTURE.sha256) · [Packed records](records.jsonl)
