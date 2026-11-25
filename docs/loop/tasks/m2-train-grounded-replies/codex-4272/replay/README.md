# Native writer and reader-slot replay

Codex, 25 November 2026. This is the supplemental replay of the two fit arms' actual Wick ordinary captures under [the unit pre-run review](../PRE-RUN.md) and [independent FIT](../eval/FIT.md). The enrolled cohorts are the eight excluded wording families per arm, then each arm's full-artifact 16-case retention cohort. No conversation is rerun or added here.

The signed integer D11 parent is a literal suffix of each packed treatment. The Wick preparation checks every frozen model, ordinary dispatch and raw capture seal, verifies capture enrollment and checks that suffix byte for byte. The transfer contains just one parent, 18 distinct model prefixes, the tokenizer, 18 captured JSONL files, the two pinned executables and the replay recipe. The target reconstructs and hashes each ordinary D11 before use.

The AOT SM89 executable runs first with PTX JIT disabled and compares a nine-case finite fixture. The Rust bridge then reconstructs the V2 prompt from actual returned history and verifies the learned CUDA path against the original capture. It compares each learned transition's integer words, active key, exact source addresses, cursor and returned token IDs, and checks the physical entry and ending slots and distance words. For ordinary fallback turns the device verifies abstention and zero learned writer steps. The previously returned signed-parent tokens enter the exact literal history for subsequent prompts. Reached and unissued turns remain separate in the returned receipt.

Use `prepare-wick.sh ROOT PREDECESSOR NEW_BUNDLE REPLAY_DRIVER` after both DEV and both retention lanes seal. Build the upload with `tar -cf - -T <(awk '{print $2}' input.sha256) input.sha256 | zstd -q -T2 -3 > upload.tar.zst` from the bundle. `run.sh BUNDLE NEW_OUTPUT DRIVER` can also run against the physical Wick GPU with its independently managed lock and driver. The supplemental GPU uses `watch-vast.sh ROOT BUNDLE LOCAL_RECEIPTS MANAGED_POD` through the charter wrapper and returns the independent seal to Wick. `summarize-wick.sh BUNDLE RETURN` checks replay receipts against the original capture and tallies counts and timings.

## Supplemental result

The first Wick preparation exposed a counting error in the preparation check. A reached turn can stop before EOS, so the ordinary client's EOS-completed counter can be lower than its emitted turn count. The two failed preparations are preserved in `replay-input-v1` and `replay-input-debug-v1`, with a trace in `replay-prepare-debug-v1.log`. The corrected `replay-input-v2` used the original 18 captures and passed every input check.

An RTX 4090 (SM89, UUID `GPU-67337732-4b39-4160-1384-9dd0c4730815`, driver `580.95.05`) passed the finite fixture and all 18 genuine cohorts. The 1,056 conversations issued 2,112 turns, of which 1,891 ended at EOS. No turn went unissued. The device and ordinary captures agreed on all 17,237 learned transitions, including emitted token IDs, active keys, original source addresses, cursor changes and entry and ending slot decisions. The physical distances matched the portable integer reader.

| Fit | Conversations | Reached turns | Learned steps | Fallback turns | Release reached |
|---|---:|---:|---:|---:|---:|
| Independent | 528 | 1,056 | 7,243 | 831 | 224 |
| Joint | 528 | 1,056 | 9,994 | 756 | 300 |
| Total | 1,056 | 2,112 | 17,237 | 1,587 | 524 |

Both 16-case retention cohorts issued 32 turns each. Independent took three learned steps on one turn and fell back on 31 turns. Joint fell back on all 32. The CUDA check on those fallback turns covers the decision to produce zero learned steps, and the replay uses the actual ordinary signed-parent tokens for the resulting history.

The full job took 80 seconds wall time. Device invocations accounted for 5.724 seconds (including invocation overhead). The compressed treatment payload was 29,039,273 bytes after the separate small finite transfer. The return was 1,510,601 bytes. The estimated charge at quoted rates and observed allocation-to-deletion time was $0.032.

The sealed return and per-cohort aggregation are on Wick under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins/` in `replay-vast-62577038-return-1/` and `replay-vast-62577038-summary.json`. The 211-member result manifest matched between the pod and Wick at SHA-256 `2ca4ca2abf42aaf87bafda490f90806e367166a2dfb94976777d616746871bea`. The staged input manifest is `cfa76cb85f1244302019f28ada588fd9893b90f952a3823bce89fa8319662e30`. The pod was released and deleted at 20:46:54 UTC.
