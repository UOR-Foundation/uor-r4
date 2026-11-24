# Conditional job evidence after the home period

Run `direct-retry-writer ARTIFACT MODE both BLIND.json` on Wick. The bounded assistant opener, dynamic current-user home relation, D11 reader, generation path and selective retry decision come from the sealed openerspan executable.

| Mode | Assistant endpoint | Offset-2 job evidence |
| --- | --- | --- |
| `pending-assistant-span` | Correct | Native |
| `pending-assistant-span-rival` | User “in” offered | Native |
| `period-job` | Correct | Independent of home copy |
| `period-job-rival` | User “in” offered | Independent of home copy |
| `period-gated` | Correct | Requires physically complete home copy |
| `period-gated-rival` | User “in” offered | Same home-copy requirement |
| `period-gated-home-rival` | Correct | Same verifier receives the original job period with the true home value start |

After the first pass finishes and before selecting a retry, the gate authenticates the copied job period and the three physical emissions of the original assistant opener. It checks each source, token, action and cursor against the original role-delimited prompt. It independently reruns the existing current-user home relation locator and checks every realized value step up to and including its period against the existing copy operator’s event, the raw emitted source and token, the reply and both cursors. The first home value read must inherit the cursor of the assistant endpoint. Each subsequent cursor must address the previous original home token.

The two offered evidence addresses are read with the existing integer Next operator. Checks include token identity and exact physical positions of both the first value and period. A verified gate enables the pre-existing job-opener evidence function. Its per-event checks, resolutions and final unresolved set retain their original meanings. The gate consumes only first-pass evidence through the period, and runs before the retry decision. The `period_evidence` receipt gives the prefix end index, verified copy length, selected addresses, incoming cursor at the period and permitted or refused ordinals. The `job_evidence` receipt gives the offset-2 job event being accounted for. Output generation and the home copy do not consume grading references.

The finite packet contains two predecessor rows per stop/continue and retry/no-retry cell. Both native outputs matched their previous executables and saved historical rows. All eleven modes replayed byte for byte and reproduced the zero-attempt abstention. On four reached rows, positive gated evidence resolved only the three offset-2 events and removed the retry while retaining an exact reply through EOS. With a wrong assistant endpoint, job-only evidence removed four necessary retries. The gated policy retained all four and their exact returned replies. The other four rows matched byte for byte in all eleven arms.

Additional finite modes exercise separate refusal conditions. `period-gated-value-rival` offers the job value’s identical first token with the correct home period. `period-gated-incomplete` cuts the evidence prefix immediately before the period. `period-gated-stale` shifts the offered period cursor back one. Alongside the wrong-period arm, these controls retained the full native result after removal of the audit object. `period-gated-unrelated` withholds the existing offset-1 direct-anchor resolution before offering the ordinary offset-2 evidence. The latter cleared ordinals 1, 2 and 3, left ordinal 0 unresolved, and the unchanged selector retried.

Copy the scripts, jq check and patch from this directory to `$writer/recipe/`. Build, reproduce finite outputs, reconstruct source and verify the seal on Wick:

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261123-codex-periodretry/writer"
prior="$runs/20261123-codex-openerspan/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The release build passed 135 runtime tests and one native-space contract check. The four-file patch reconstructed the edited sources against the sealed 23,971-file inventory. Candidate manifest SHA-256 is `45412b1c70869b8d3b310c51939a63355693105bae30e4ac9be7322ece184b0f`. Executable SHA-256 is `e1aabc6318f0e4cca72526dfb69c42336648fc9effb66c555c504c2c9b41946a`.
