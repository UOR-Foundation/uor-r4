# Invert the live terminal choice and reread the original instruction

Run `direct-retry-writer ARTIFACT MODE both BLIND.json`. All modes inherit the same D11 artifact, job and home readers, original period gate, unresolved-miss and exhausted-lookup retry, 48-emission budget and fallback.

| Mode | First-pass choice | First-pass observation |
| --- | --- | --- |
| `exhaust-clean` | Native | Existing traces |
| `terminal-swap` | Invert the consumed stop/home choice | Existing traces and mutation receipt |
| `terminal-check` | Native | Reread original request and check emitted suffix |
| `terminal-swap-check` | Invert the consumed stop/home choice | Reread original request and check emitted suffix |

The writer obtains the choice index from the pending-action reader after it has verified two physical job/home sentences. A signed omission or verified false repeat condition selects the successor immediately after home. A repeat selects the restore row only after the required job copy reaches its original period. At that decision the mutation additionally checks the original job declaration, the unique original current-user home assertion and period, and the actual incoming physical period. It inverts the stop/home destination once on the first attempt. The live selector routes the effective action through the existing row, home source resolver, fourth-home copy and finish operators. The prior user instruction remains present in the original prompt and parsed plan.

The checker runs after generation. It parses the terminal clause again from the original user turn and derives the expected action from that fresh parse. It locates the decision using the pending reader’s physical job/home and repeat witnesses. It derives the executed action from the actual selected row’s form, literal entry, emitted token and source. Stop requires a terminal EOS at the decision. Home requires the three-token home opener, the entire contiguous original current-user home value through its physical period, and emitted EOS. The `terminal_check` object contains the independently parsed plan and original token positions, requested and executed actions, selected row, physical source positions, completeness and match status. It receives neither the mutation receipt nor the original cached action. Its decision has no path into emitted tokens, miss accounting, discard or retry.

The finite packet contains four matched pairs from the predecessor’s sealed ordinary capture. It crosses both terminal actions, owed and unowed job repeat, and presence or absence of the predecessor period-evidence receipt. All eight mutations selected the opposite action and produced the alternate matched reply through physically emitted EOS. All original tokens and source steps before the selection were identical. The independent readback produced eight clean matches and eight swapped mismatches. Removing only that readback reproduced the entire corresponding unchecked result. Native retry retained all eight alternate replies. The clean mode reproduced the previous executable and archived rows byte for byte. Every mode replayed, and all four reproduced the zero-attempt fixture. A runtime fixture refuses incomplete and same-token wrong-address home suffixes and verifies that the inversion cannot run twice.

Place the scripts, jq check and patch under `$writer/recipe/` and reconstruct on Wick:

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261124-codex-actionswap/writer"
prior="$runs/20261123-codex-exhaustretry/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The release build passed 137 runtime tests and the native-space contract check. The five-file patch reconstructed against all 23,971 inventoried source files. Candidate manifest SHA-256 is `154adf492ea52a87e61e7279d10a516b69daa3c7ccf3eae592aedcb2739f452e`. Executable SHA-256 is `bbced7b1a2532c9cb2876050e80bfe0ce29cb5cfef5eec4e105bd42a7ac8eade`.
