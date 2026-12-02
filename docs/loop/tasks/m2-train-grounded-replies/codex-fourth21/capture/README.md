# Ordinary Wick capture for the fourth-home panel

The panel has 64 matched pairs and 128 conversations. Eight new short value pairs appear in both job and home assignments under the four wordings from #4151. Both matched conversations share the first user turn and the first three reference sentences. The stop instruction reads `Then stop.` The continue instruction inserts ` repeat the second home sentence exactly as the fourth sentence and` between `Then` and ` stop.` The insertion takes 22 tokens in every pair. The complete references take 20–26 tokens for stop and 27–33 tokens for continue, including EOS. [Manifest](manifest.json) · [Token alignments](user-intent-diff-planned.json) · [Reference lengths](reference-cap-check.json)

The pinned TRAIN stream has zero exact bare or leading-space token-sequence matches for 144 distinct full user turns and 16 values. The 1,792-row prior index includes the complete #4151 capture and has zero shared IDs, full turns or values. The case-insensitive literal scan of 191 tracked fixture and manifest paths found zero hits. [TRAIN turns](train-overlap.json) · [TRAIN values](train-value-overlap.json) · [Prior capture comparison](old-capture-overlap.json) · [Scanned paths](novelty-scan-paths.txt)

The stock `uor-chat` runs each script in a fresh process on Wick, using literal-role protocol 2, the frozen D11 and tokenizer, and a 48-token reply cap. The validator checks that the second prompt includes the actual first assistant reply through EOS. It verifies both original source spans and requires matched job and home coordinates for both members. The strict writer packet holds the fixed forms and rows of opaque ID, role, prompt IDs, ordinary reply IDs, and the original job and home entry addresses. The manifest and answer references are separate grader inputs. [Packed raw records](records.jsonl) · [Reachability](reachability.json) · [Job source](source-check.json) · [Home source](home-source-check.json) · [Paired addresses](paired-source-address-check.json) · [Writer schema](home-writer-schema-check.json)

All 128 stock client processes exited zero. Every first and second reply ended on EOS, and both members reached the second turn in all 64 pairs. Every job and home source starts at a token that contains the separator and the beginning of the value. Capture ran from 01:54:02 to 01:55:43 UTC on November 22. [Process exits](exits.txt) · [Capture verification](capture-check.txt)


## Replay

The Wick root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-fourth-home/capture`. Use a fresh directory with the capture tool, preparation script, validator, and frozen input list. Run `./prepare-wick.sh "$C"` and verify the prepared panel against the sealed references and checks. From the source checkout, pass the paths in `novelty-scan-paths.txt` to `rg -inF -f novelty-needles.txt` and require zero hits. Recreate the preseal with the relative paths listed in the original `PRESEAL.sha256` and check it before invoking the client.

```sh
cd "$C"
sha256sum -c PRESEAL.sha256
date -u +%FT%TZ > capture-start.utc
owned-capture-target/release/third-period-ordinary-capture "$C" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc
./validate-capture.sh "$C"
```

The validator reproduces each raw file from the packed records before computing the capture checksums. [Preseal](PRESEAL.sha256) · [Capture seal](CAPTURE.sha256)
