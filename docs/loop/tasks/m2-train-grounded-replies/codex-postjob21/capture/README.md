# Ordinary Wick capture for the post-job lookup panel

The panel crosses eight new value pairs, both job and home assignments, and the four wordings from the fourth-home panel. Each of the 64 matched pairs includes a stop and a continue conversation. The two members share the first user turn, job and home source positions, and the first three reference sentences. Continue inserts 22 user tokens into the stop wording and appends the repeated home sentence to the reference. References through EOS use 20–25 tokens for stop and 27–33 for continue under the 48-token cap. [Manifest](manifest.json) · [Balance](preseal-balance.json) · [Reference lengths](reference-cap-summary.json) · [Planned token diff](user-intent-diff-planned.json)

An initial value, `bark pool`, matched one leading-space token sequence in TRAIN. That preflight is retained separately on Wick at `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-job/capture-preflight-rejected`. Its replacement, `iron porch`, was selected before any capture. All 144 distinct full user turns and 16 values in the final panel have zero bare or leading-space token-sequence matches in the pinned TRAIN stream. The inherited 1,920-row index includes the fourth-home capture. The supplemental index covers 2,208 rows from 20 earlier Wick manifests. Both comparisons found zero shared IDs, full turns, or values. A case-insensitive literal scan of 481 tracked fixture and manifest paths found zero hits. [TRAIN turns](train-overlap.json) · [TRAIN values](train-value-overlap.json) · [Inherited index comparison](old-capture-overlap.json) · [Additional manifest comparison](additional-prior-overlap.json) · [Indexed manifest hashes](checked-prior-manifests.sha256) · [Scanned fixture paths](novelty-scan-paths.txt)

The frozen stock client starts each script in a fresh process with literal-role dialogue protocol 2 and the pinned integer D11 and tokenizer. The validator requires that the second prompt begin with the exact first prompt and actual generated assistant reply through EOS. It checks the original job and home spans, agreement of home coordinates within each pair, and the strict writer schema. The writer input contains the fixed forms and rows of opaque ID, role, prompt IDs, ordinary reply IDs, and original job and home entry addresses. References and intent labels reside in the grader manifest. [Frozen inputs](frozen-inputs.sha256) · [Validation](validate-capture.sh) · [Writer schema](home-writer-schema-check.json)

The complete Wick capture directory is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-job/capture`. Its preseal was verified before starting the stock client. To replay, copy the capture tool, preparation and validation scripts, and frozen input list to a fresh Wick directory. Run `./prepare-wick.sh "$C"`, use the indexed Wick manifests and tracked fixture paths to repeat the additional novelty checks, and recreate the preseal from the listed paths before dispatching the stock client.

```sh
cd "$C"
sha256sum -c PRESEAL.sha256
date -u +%FT%TZ > capture-start.utc
owned-capture-target/release/third-period-ordinary-capture "$C" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc
./validate-capture.sh "$C"
```

The validator reconstructs every raw file from the packed records and verifies the capture seal. [Preseal](PRESEAL.sha256) · [Capture seal](CAPTURE.sha256)

All 128 stock client processes exited zero from 02:15:32 to 02:17:13 UTC on November 22. All 256 replies reached EOS, both members of all 64 pairs reached turn two, and the validator checked all 128 original job and home spans. Eight job rows and eight home rows have a standalone separator token at the entry. Their paired coordinates passed validation. [Reachability](reachability.json) · [Job source verification](source-check.json) · [Home source verification](home-source-check.json) · [Paired addresses](paired-source-address-check.json) · [Raw records](records.jsonl)
