# Ordinary Wick capture for the third-period panel

The panel contains 64 matched pairs and 128 conversations. Eight value pairs appear in both job and home assignments under four wordings from the near arm of the [source-witness panel](../../codex-witness21/capture/README.md). Both members ask for the job, home, and original job sentences in that order. The shared instruction ends with `Then stop.` in the stop member. The continue member inserts ` repeat the second home sentence exactly as the fourth sentence and` between `Then` and ` stop.` Both members use the same first user turn, home fact, original repeat-job instruction, and final question.

The addition occupies 22 tokens in each pair. The complete encoded first three target sentences match before EOS. Stop targets need 20–28 tokens and continue targets need 27–37 tokens, including EOS. The current-user suffix uses 87–102 tokens for stop and 109–124 tokens for continue. [Token alignments](user-intent-diff-planned.json) · [Reference lengths](reference-cap-check.json)

The pinned TRAIN scan found zero exact bare or leading-space token-sequence matches for all 144 distinct complete user turns and all 16 values. The prior-capture index covers 1,664 rows including #4150. It has zero shared IDs, values, and complete turns. The separate case-insensitive literal scan of 45 tracked manifest and fixture files found zero matches. [TRAIN turns](train-overlap.json) · [TRAIN values](train-value-overlap.json) · [Prior captures](old-capture-overlap.json) · [Manifest scan paths](novelty-scan-paths.txt)

Each two-turn script runs in a fresh ordinary `uor-chat` process with the pinned D11, tokenizer, literal-role protocol 2 and 48-token reply cap. The dispatch checks the actual first assistant EOS and requires the complete first prompt and reply through EOS at the beginning of the second prompt. An independent decode checks each original job source span. The home check reconstructs the encoded current-user suffix, then checks that adding the captured first history length to the presealed home coordinates gives the observed prompt coordinates. Both members share identical original job and home spans, and the added tokens start after the home fact and original job repeat request. The writer packet contains only `job_form`, `home_form`, and rows with `id`, `role`, `prompt`, `ordinary_reply`, `job_entry_start`, and `home_entry_start`. [Actual token alignments](user-intent-diff.json) · [Job source](source-check.json) · [Home source](home-source-check.json) · [Paired addresses](paired-source-address-check.json) · [Writer schema](home-writer-schema-check.json)

All 128 processes exited zero, reached the second turn after first-turn EOS, and ended the ordinary second reply on EOS. Both members reached the second turn in all 64 pairs. All job and home source entries use a token containing the separator and the beginning of the value. [Process exits](exits.txt) · [Reachability](reachability.json)

## Replay

The original Wick root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-third-period/capture`. Use a fresh directory with the [capture source](tool), [input list](frozen-inputs.sha256), and [validator](validate-capture.sh).

```sh
cd "$C"
sha256sum -c frozen-inputs.sha256
CARGO_TARGET_DIR="$C/owned-capture-target" cargo build --release --offline --locked --manifest-path tool/Cargo.toml
bins=owned-capture-target/release
tokenizer=$(awk 'NR == 3 {print $2}' frozen-inputs.sha256)
train=$(awk 'NR == 4 {print $2}' frozen-inputs.sha256)
train_overlap=$(awk 'NR == 5 {print $2}' frozen-inputs.sha256)
"$bins/third-period-ordinary-capture" "$C" prepare
"$bins/user-intent-diff" "$tokenizer" "$C" planned > user-intent-diff-planned.json
"$bins/home-source-entry" "$tokenizer" "$C" planned > home-source-spans-planned.json
"$train_overlap" "$tokenizer" "$train" manifest.json > train-overlap.json
jq 'map(.turns = [.job_value, .home_value])' manifest.json > train-value-input.json
"$train_overlap" "$tokenizer" "$train" train-value-input.json > train-value-overlap.json
```

Verify the prepared panel against the committed manifest, source coordinates and novelty checks. For a local replay seal, pin those validated inputs, the scripts and the built tools to `PRESEAL.sha256`. Then capture the replies and reconstruct the strict writer packet.

```sh
date -u +%FT%TZ > capture-start.utc
"$bins/third-period-ordinary-capture" "$C" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc
./validate-capture.sh "$C"
```

The validator unpacks and compares every script, transcript, and stderr file byte for byte before computing the output checksums. [Preseal](PRESEAL.sha256) · [Capture seal](CAPTURE.sha256) · [Packed records](records.jsonl)
