# Read one successor from the verified third opener

The isolated Wick writer applies [writer.patch](writer.patch) to the sealed [#4243 writer](https://github.com/UOR-Foundation/uor-r4/pull/4243). All three arms keep the authenticated third opener, original copy intervals, HOME and STOP/JOB decisions, verified EOS, 48-token cap and exhaustion retry.

```sh
statement-release D11 next-native BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 next-authenticated BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 next-wrong-address BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
```

The old opener sidecar remains unchanged. The new sidecar is `{"rows":[{"id":"case-id","rival_your_index":70}]}`. It supplies the position of ` Your` in the current user turn. Both copies and the earlier assistant job prefix must already have passed the #4243 guards. The candidate compares the same current assistant ` Your` carry in all arms before the next lookup. Both source bigrams must be ` Your job`, with distinct third tokens. The wrong-address triple must lie within the current user content and outside the copy intervals.

Both diagnostic arms use the native integer `Entry::Next` under the same temporary ceiling, the exclusive end of the verified first assistant job sentence. The operator reads directly from the tape. The authenticated arm uses the true incoming assistant cursor. The wrong-address arm uses the supplied user cursor. The emitted ` job` source becomes the outgoing cursor. The next lookup immediately returns to the ordinary range and selection. The writer records the physically stored following token, whether the native operator could see it, the native held and Ladder proposals, and the exact raw emission or exhaustion at that position.

`job_successor_receipt` is present on the first lookup after the selected authentic opener and remains null on a STOP or a cap at the opener. A selected successor has action `job_successor_next`, raw kind 12, form 1223, the serialized Next entry at raw words 16–20, and the source and token at words 21–22. Raw word 14 keeps the ordinary lookup cursor. The receipt's `lookup_cursor` records the temporary cursor passed to Next. The ordinary proposal retains its own raw words, with all 23 words set to the missing sentinel if the ordinary lookup exhausted. The actual next lookup uses the emitted source as its cursor and appears under `connector_lookup`.

## Archived controls

All three arms preserved the sealed #4243 STOP traces for 32 of 32 cases. Removing the new receipt from the native arm reproduced #4243's authenticated-opener output byte for byte for all 64 cases. On 32 repeat cases, the addressed arms reached the same ` job` token at their distinct physical sources after matching the inherited raw prefix. The later ordinary Ladder lookup emitted ` is` on all 32 in each addressed arm. Its source field was null. The true token following the authentic read was 435 and out of range for the native Next read. The token following the user read was 259 and in range. The authentic arm did not reach the original job address at its next value step. [Archived connector counts](finite-summary.json)

The cap controls ended immediately after the opener or after the selected successor. A mismatched user bigram returned the inherited #4243 behavior in both addressed arms. An unverified opener never triggered the successor lookup. The parser rejected duplicate successor IDs. The Rust suite passed 141 tests, including a check that the sidecar address resolves in the current user turn and that its physical prefix matches and diverges at the third token.

## Reproduce on Wick

The original and candidate executables, complete source identities, native-space check and Rust test log are pinned in the [candidate seal](CANDIDATE.sha256). The recipes use the archived calibration and the unchanged D11 artifact on Wick's ZFS dataset.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261124-codex-jobsuccessor"
writer="$run/writer"
prior="$runs/20261124-codex-jobopener/writer"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mkdir "$run/independent-writer"
bash "$writer/recipe/build-wick.sh" "$run/independent-writer" "$prior"
bash "$writer/recipe/reconstruct-check-wick.sh" "$writer" "$run/independent-writer"
```

The independent build verified the same source-tree hashes and reproduced the complete raw traces byte for byte on one archived repeat in each arm and one archived STOP. The build at a different path produced a different executable hash. Both executable hashes and the replay records are pinned. [Independent reconstruction](RECONSTRUCTION.sha256)
