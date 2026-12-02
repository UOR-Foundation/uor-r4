# Ordinary Wick capture

The initial sealed panel has 144 attempts. Each attempt ran a fresh ordinary `uor-chat` process on Wick with literal-role protocol 2 and a 48-token per-turn cap. Its script supplies two user messages. The client generated the first assistant reply and decided whether to advance to the second turn. All 144 processes exited zero on their first invocation. The separately sealed [split-space bridge](../split-capture/README.md) adds 16 attempts.

| Cohort | Attempts | Second question reached | Second reply EOS | Second reply capped |
| --- | ---: | ---: | ---: | ---: |
| Fresh job then home bridge | 64 | 64 | 23 | 41 |
| Fresh both-facts-first | 64 | 6 | 3 | 3 |
| Historical dual-fact supplement | 16 | 16 | 14 | 2 |

Eight new two-word value pairs appear in both job and home assignments. The both-facts-first histories cover two assertion orders and both job question wordings. The bridge places the job assertion in the first turn and the home assertion before the question in the second turn. It matches familiar and paraphrased job questions with familiar and paraphrased home questions for every assignment. Five of the eight pairs share the first job-value token in both assignments.

The historical supplement uses four dual-fact first turns previously observed to reach EOS. Four new second turns per history contain two neutral prefaces ending in the familiar job question, one alternate job question, and one neutral preface ending in the familiar home question. Each first turn matched the earlier raw prompt IDs, reply IDs, reply text, user message, stop reason and actual EOS. [Historical first-turn checks](historical-first-turn-validation.json)

All fresh values and first turns, fresh bridge second turns, and supplemental second turns had zero case-insensitive literal hits across the 42 prior documentation manifest files enumerated in [local-novelty.json](local-novelty.json). The pinned reader TRAIN scan counted bare and leading-space full utterance matches. Both bridge turns were absent for all 64 rows. Both-facts-first had 64 absent first turns and 32 absent second turns, with intentional reuse of the familiar wording. Both turns had zero occurrences for all 16 supplement rows, whose first turns deliberately reuse earlier evaluation histories. These are full utterance counts. [Reader TRAIN scan](train-overlap.json)

## Source coordinates and dispatch

The preparation tool maps the byte range immediately after the text `My current job is` through the character before the period into the bound tokenizer's first role-framed prompt. It verifies that decoding that exact token slice recovers the complete substring, including the space, and that the following token decodes to a period. `job_entry_start` is the first token in that slice. `job_value_start` is the first token that overlaps the first non-space value byte. They coincide for 140 rows and differ by one in four rows from one historical first turn. `job_value_end` is the half-open end in the validation file. The two starts go into dispatch with the actual second prompt and ordinary second reply IDs. The manifest contains textual references.

All 144 independently reconstructed first prompts matched the actual first prompt. For every reached second question, the actual prompt begins with those first prompt IDs followed by the actual first reply IDs through EOS. Each recorded stop had EOS ID 1 or exactly 48 emitted IDs ending in a non-EOS token. A reached question means that the transcript contains the second turn, including when its reply hits the cap.

## Evidence and reproduction

The frozen client, D11, tokenizer and original reader TRAIN identities are listed in [frozen-inputs.sha256](frozen-inputs.sha256). The client also reported reader SHA-256 `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b` for every transcript. [PRESEAL.sha256](PRESEAL.sha256) was written before the first invocation and binds the scripts, manifest, source spans, source, executable and novelty checks. [CAPTURE.sha256](CAPTURE.sha256) binds raw outputs, timestamps, exits, dispatch and packed records. The remote capture retains the original directories. The JSONL record supplies the exact script, transcript and stderr as strings, each verified byte for byte against the corresponding original. [RECORDS.sha256](RECORDS.sha256)

The root on Wick is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-persistent-cursor/capture`. The Rust tool under [tool](tool) builds there offline with its own `CARGO_TARGET_DIR="$C/owned-capture-target"`, where `C` is the capture root. The target executable is `persistent-ordinary-capture`. Its `prepare` command requires a fresh output root and writes the manifest, source spans and two-user scripts. Its `capture` command takes the prepared root and creates one transcript and stderr file per row. Existing output directories cause these commands to fail. [tool/dispatch.jq](tool/dispatch.jq) reconstructs the dispatch file from the manifest, source spans and parsed records.

The Wick `paired` directory concatenates both sealed manifests, both source spans and both reached-only dispatch row arrays in capture then split-capture order. Its 160 transcripts are byte-identical copies from those two captures. The [adapter checksum list](PAIRED.sha256) binds the component seals and adapter files. The two component records retain the 58 attempts that ended at the first-turn cap; the combined dispatch has 102 reached rows.
