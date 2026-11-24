# Wrong physical source immediately after a completed home copy

Run `direct-retry-writer ARTIFACT MODE both BLIND.json` on Wick. The CLI keeps the periodretry blind schema and fixed D11 artifact. The two clean modes use the sealed predecessor’s original paths.

| Mode | First-pass boundary operation | Retry policy |
| --- | --- | --- |
| `pending-assistant-span` | Ordinary selection | Native selective |
| `period-gated` | Ordinary selection | Period-gated job evidence |
| `suffix-wrong-native` | Read the original job value start | Native selective |
| `suffix-wrong-gated` | Read the original job value start | Period-gated job evidence |
| `suffix-unverified` | Offer the current user’s “in” at the assistant endpoint, then run the same suffix guard | Native selective |

The intervention is armed only on the first attempt. At the first home span release it applies the existing period verifier to the actual output prefix, checks that both incoming and lookup cursors address the completed original home period, and verifies that this is the immediately following decision. The intervention reads the original job value start using the existing integer Next operator on the live tape. The supplied job anchor is common to all arms and is rechecked against the original prompt.

Native form and ladder lookup and their misses occur before this replacement. Ordinary writer operators resolve the selected proposal first. If its physical source differs, the diagnostic substitutes the job read before recording the emitted step and finishing its miss bookkeeping. The ordinary decode loop then advances the cursor and history, appends the token, and tests for EOS. This ordering allows displacement of a genuine EOS and allows subsequent decisions and misses to follow the changed token and address. The usual selective retry examines the resulting ledger. No synthetic miss is inserted.

The attempt’s `suffix_read` distinguishes the native proposal, the ordinarily selected emission, and the offered source and token. It also records the boundary index, original home entry, original period index and source, and both cursors. The changed step retains the original native `proposal_raw` and records the Next operator and emitted physical source under `post_home_wrong_source`. The second pass uses the original writer.

The finite packet contains ten predecessor rows. Six reached the boundary, two each with ordinary next tokens EOS, “You”, and “Your”. The four remaining rows cover both terminal instructions with no eligible completed opener. Both clean modes matched the previous executable and archived records byte for byte. All five modes and the zero-attempt fixture replayed. The wrong-assistant-opener control matched the predecessor’s wrong-opener output. Both perturbation policies emitted the same incorrect first attempt on all six reached rows. The native selector retained ordinals 1, 2 and 3 and recovered six exact replies through EOS on retry. The gated selector cleared them, skipped retry, and returned six inexact replies. The four unaffected rows remained byte-identical.

Copy the two build/seal scripts, finite script, jq check and patch to `$writer/recipe/`. Reconstruct, build and verify on Wick:

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261123-codex-posthomesource/writer"
prior="$runs/20261123-codex-periodretry/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The release build passed 135 runtime tests and the native-space contract check. The three-file patch reconstructed the changed sources against the 23,971-file inventory. Candidate manifest SHA-256 is `dc3899ab29c79aa403e6d9096754687d88561ab5a4117ae8db0eea0116dad2d5`. Executable SHA-256 is `033be14607b87c2ff7b1a955232a81971fd7c24b77cdcc6a3562321b272ea0d7`.
