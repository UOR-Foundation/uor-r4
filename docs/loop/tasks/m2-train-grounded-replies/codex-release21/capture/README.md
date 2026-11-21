# Wick ordinary serving capture

Each of the 128 attempts started a fresh stock integer `uor-chat` process on Wick with literal-role protocol 2 and a 48-token cap for each reply. Each script supplied two user turns. The client generated the intervening assistant reply and its EOS before it used the second user turn. All processes exited zero, and all reached the second question.

| Capture | Intent | Attempts | First EOS | Second EOS | Second reply capped |
| --- | --- | ---: | ---: | ---: | ---: |
| Three fresh question wordings | Stop after the job | 48 | 48 | 14 | 34 |
| Three fresh question wordings | Continue with the residence | 48 | 48 | 12 | 36 |
| Familiar question ending | Stop after the job | 16 | 16 | 7 | 9 |
| Familiar question ending | Continue with the residence | 16 | 16 | 7 | 9 |

Eight new value pairs occur in both job and residence assignments. Each matched intent pair has the same job assertion in its first turn and the same residence assertion in its second. All scripts begin with the job assertion. Three wording families end with distinct questions and vary the placement of the job-only or job-then-residence instructions. The separately sealed [familiar-suffix capture](../capture-familiar/README.md) places those instructions before the shared question `What is my current job?`. All 128 dispatch rows use the job role. The convention in the stop reference is ` Your job is <job>.`. The continue reference adds ` You live in <home>.`.

The same ordinary first prompt IDs, reply IDs through EOS, reply text and stop reason were reproduced for all eight questions in each of the 16 job assignments. Every second prompt began with the actual first prompt and reply IDs, including EOS. The held-out check found zero bare or leading-space copies of any complete user turn in the pinned reader TRAIN stream. A literal scan found zero case-insensitive hits for the 16 values or complete turns in the 35 tracked documentation manifests enumerated in [novelty-scan-paths.txt](novelty-scan-paths.txt). This scan covers full registered strings. The familiar suffix was deliberately reused. [TRAIN check](train-overlap.json)

## Source coordinates

The tokenizer counted tokens against the byte slice immediately after `My current job is` through the start of the period. The decoded slice begins with the separating space, and the following token decodes to a period. The validation dispatch has both the separator-inclusive `job_entry_start` and the `job_value_start` that first overlaps a non-space value byte. These start positions differ by one for 16 attempts across the two captures involving `ivory trestle` and `ivy pavilion`. The earlier independent `check-job-source --entry` verified 128 original user spans and 128 reached dispatches. [Independent source check](paired-source-check.json)

The writer input retains the previous strict row shape with `id`, `role`, `prompt`, `ordinary_reply`, and `job_entry_start`. Row IDs are BLAKE3 hashes of the two user turns separated by a newline. Joined writer rows are sorted by hash. The manifest binds intents, pair IDs, job and residence values, first sentences and the full textual references. The [manual grading control](positive-control.json) supplies a two-sentence positive, an early EOS after the first sentence and excessive continuation after both sentences.

## Seals and replay

The capture root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-value-release` on Wick. It contains `capture`, `capture-familiar`, and `paired`. The first two have their own manifests, source spans, checksummed scripts, ordinary transcripts, and stderr. The joined directory contains a strict writer packet, validation dispatch, combined manifest and source spans, and byte-identical copies of all 128 transcripts. [Joined seal](PAIRED.sha256)

The training stream, tokenizer, D11 artifact and prior frozen stock client passed the [input hashes](frozen-inputs.sha256) before each capture. Each build used its own target directory. The [input seal](PRESEAL.sha256) precedes the first invocation and the [capture seal](CAPTURE.sha256) covers the outputs. The [packed records](records.jsonl) contain exact UTF-8 script, transcript and stderr strings. All packed fields were extracted and compared byte for byte against raw outputs on Wick. The absolute paths in these seals refer to the original Wick files.

For a reproduction, stage [tool](tool) and `frozen-inputs.sha256` in a fresh Wick directory and build with an isolated target.

```sh
cd "$C"
sha256sum -c frozen-inputs.sha256
CARGO_TARGET_DIR="$C/owned-capture-target" cargo build --release --offline --locked --manifest-path tool/Cargo.toml
owned-capture-target/release/value-release-ordinary-capture "$C" prepare
```

Seal the prepared inputs and use the tool's `capture` command against the prepared directory. It creates the transcript and stderr directories and prints all process exits. Pack UTF-8 files as JSONL objects with `id`, `script`, `transcript` and `stderr` fields. Build and verify the dispatch from the new capture as follows.

```sh
jq -n --slurpfile manifest manifest.json --slurpfile spans source-spans.json \
  --slurpfile records records.jsonl -f tool/dispatch.jq > checked-dispatch.json
jq 'del(.reachability)' checked-dispatch.json > dispatch.json
jq '{job_form,home_form,rows:[.rows[]|{id,role,prompt,ordinary_reply,job_entry_start}]}' \
  dispatch.json > writer-input.json
"$CHECK" --entry "$TOKENIZER" "$C" dispatch.json 96
```

Use a separately prepared target and a count of 32 for the familiar-suffix capture. For the joined packet, concatenate both manifest and source-span arrays, merge the validation and writer rows in ID order, and verify with a count of 128.
